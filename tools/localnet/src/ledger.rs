use crate::costs;
use anyhow::{anyhow, bail, ensure, Result};
use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};
use soroban_env_host::{
    budget::Budget,
    e2e_invoke::{
        entry_size_for_rent, invoke_host_function, RecordingInvocationAuthMode,
        RecordingInvocationAuthParams, TtlLedgerEntryMeta,
    },
    fees::{FeeConfiguration, RentFeeConfiguration},
    storage::{EntryWithLiveUntil, SnapshotSource},
    xdr::*,
    Host, HostError, LedgerInfo, ModuleCache,
};
use soroban_simulation::{
    simulation::{
        simulate_invoke_host_function_op, InvokeHostFunctionSimulationResult,
        SimulationAdjustmentConfig,
    },
    NetworkConfig,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

pub const PASSPHRASE: &str = "Test SDF Network ; September 2015";
pub const PROTOCOL: u32 = 30;
const BASE_RESERVE: i64 = 5_000_000;
const BASE_FEE: i64 = 100;
const FRIENDBOT: i64 = 100_000_000_000;

type Entries = BTreeMap<LedgerKey, (LedgerEntry, Option<u32>)>;

pub struct Receipt {
    pub ledger: u32,
    pub close_time: u64,
    pub ok: bool,
    pub envelope: TransactionEnvelope,
    pub result: TransactionResult,
    pub meta: TransactionMeta,
}

pub struct Ledger {
    pub sequence: u32,
    /// Seconds that skipped ledgers would have taken.
    pub skipped: u64,
    pub entries: Entries,
    pub receipts: BTreeMap<[u8; 32], Receipt>,
    // Validators keep live contracts compiled, so calls do not pay to parse them.
    modules: ModuleCache,
}

struct Snapshot(Entries);
impl SnapshotSource for Snapshot {
    fn get(&self, key: &Rc<LedgerKey>) -> Result<Option<EntryWithLiveUntil>, HostError> {
        Ok(self.0.get(key).map(|(e, ttl)| (Rc::new(e.clone()), *ttl)))
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs()
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn bytes(value: &impl WriteXdr) -> Result<Vec<u8>> {
    Ok(value.to_xdr(Limits::none())?)
}

fn account_key(id: &AccountId) -> LedgerKey {
    LedgerKey::Account(LedgerKeyAccount {
        account_id: id.clone(),
    })
}

fn trust_asset(asset: &Asset) -> Result<TrustLineAsset> {
    Ok(match asset {
        Asset::CreditAlphanum4(a) => TrustLineAsset::CreditAlphanum4(a.clone()),
        Asset::CreditAlphanum12(a) => TrustLineAsset::CreditAlphanum12(a.clone()),
        Asset::Native => bail!("native asset has no trustline"),
    })
}

fn trust_key(id: &AccountId, asset: &TrustLineAsset) -> LedgerKey {
    LedgerKey::Trustline(LedgerKeyTrustLine {
        account_id: id.clone(),
        asset: asset.clone(),
    })
}

fn issuer(asset: &Asset) -> Result<AccountId> {
    match asset {
        Asset::CreditAlphanum4(a) => Ok(a.issuer.clone()),
        Asset::CreditAlphanum12(a) => Ok(a.issuer.clone()),
        Asset::Native => bail!("native asset has no issuer"),
    }
}

fn network_config() -> NetworkConfig {
    NetworkConfig {
        fee_configuration: FeeConfiguration {
            fee_per_instruction_increment: 25,
            fee_per_disk_read_entry: 6250,
            fee_per_write_entry: 10000,
            fee_per_disk_read_1kb: 1786,
            fee_per_write_1kb: 3500,
            fee_per_historical_1kb: 16235,
            fee_per_contract_event_1kb: 10000,
            fee_per_transaction_size_1kb: 1624,
        },
        rent_fee_configuration: RentFeeConfiguration {
            fee_per_write_1kb: 3500,
            fee_per_rent_1kb: 12000,
            fee_per_write_entry: 10000,
            persistent_rent_rate_denominator: 1402,
            temporary_rent_rate_denominator: 2804,
        },
        tx_max_instructions: 400_000_000,
        tx_memory_limit: 41_943_040,
        cpu_cost_params: costs::cpu(),
        memory_cost_params: costs::memory(),
        min_temp_entry_ttl: 17_280,
        min_persistent_entry_ttl: 120_960,
        max_entry_ttl: 3_110_400,
    }
}

impl Ledger {
    pub fn new() -> Result<Self> {
        let modules = ModuleCache::new(&Host::default()).map_err(|e| anyhow!("{e:?}"))?;
        Ok(Self {
            sequence: 1_000,
            skipped: 0,
            entries: BTreeMap::new(),
            receipts: BTreeMap::new(),
            modules,
        })
    }

    /// The time that contracts see. Whether a transaction came too late is still a question
    /// for the wall clock, because that is the one its sender looked at.
    pub fn clock(&self) -> u64 {
        now() + self.skipped
    }

    fn info(&self) -> LedgerInfo {
        let config = network_config();
        LedgerInfo {
            protocol_version: PROTOCOL,
            sequence_number: self.sequence,
            timestamp: self.clock(),
            network_id: sha256(PASSPHRASE.as_bytes()),
            base_reserve: BASE_RESERVE as u32,
            min_temp_entry_ttl: config.min_temp_entry_ttl,
            min_persistent_entry_ttl: config.min_persistent_entry_ttl,
            max_entry_ttl: config.max_entry_ttl,
        }
    }

    fn put(&mut self, key: LedgerKey, data: LedgerEntryData, ttl: Option<u32>) {
        let entry = LedgerEntry {
            last_modified_ledger_seq: self.sequence,
            data,
            ext: LedgerEntryExt::V0,
        };
        self.entries.insert(key, (entry, ttl));
    }

    /// Install contract code the way an earlier upload transaction would have left it.
    pub fn preload_wasm(&mut self, code: &[u8]) -> Result<String> {
        let hash = Hash(sha256(code));
        let source = AccountId(PublicKey::PublicKeyTypeEd25519(Uint256([7; 32])));
        self.create_account(&source, FRIENDBOT);
        let upload = HostFunction::UploadContractWasm(code.to_vec().try_into()?);
        let done = self.simulate(upload, &source)?;
        done.invoke_result
            .map_err(|e| anyhow!("wasm rejected: {e:?}"))?;
        let entry = done
            .modified_entries
            .into_iter()
            .find_map(|d| d.state_after)
            .ok_or_else(|| anyhow!("upload changed nothing"))?;
        let ttl = self.sequence + network_config().min_persistent_entry_ttl;
        self.put(
            LedgerKey::ContractCode(LedgerKeyContractCode { hash: hash.clone() }),
            entry.data,
            Some(ttl),
        );
        self.modules
            .parse_and_cache_module_simple(&Host::default(), PROTOCOL, code)
            .map_err(|e| anyhow!("wasm did not compile: {e:?}"))?;
        Ok(hash.0.iter().map(|b| format!("{b:02x}")).collect())
    }

    fn create_account(&mut self, id: &AccountId, balance: i64) {
        let data = LedgerEntryData::Account(AccountEntry {
            account_id: id.clone(),
            balance,
            seq_num: SequenceNumber(i64::from(self.sequence) << 32),
            num_sub_entries: 0,
            inflation_dest: None,
            flags: 0,
            home_domain: String32::default(),
            thresholds: Thresholds([1, 0, 0, 0]),
            signers: VecM::default(),
            ext: AccountEntryExt::V0,
        });
        self.put(account_key(id), data, None);
    }

    pub fn friendbot(&mut self, id: &AccountId) -> Result<()> {
        ensure!(
            !self.entries.contains_key(&account_key(id)),
            "account already funded"
        );
        self.sequence += 1;
        self.create_account(id, FRIENDBOT);
        Ok(())
    }

    fn account(&mut self, id: &AccountId) -> Option<&mut AccountEntry> {
        match &mut self.entries.get_mut(&account_key(id))?.0.data {
            LedgerEntryData::Account(a) => Some(a),
            _ => None,
        }
    }

    fn trustline(&mut self, id: &AccountId, asset: &TrustLineAsset) -> Option<&mut TrustLineEntry> {
        match &mut self.entries.get_mut(&trust_key(id, asset))?.0.data {
            LedgerEntryData::Trustline(t) => Some(t),
            _ => None,
        }
    }

    pub fn simulate(
        &self,
        function: HostFunction,
        source: &AccountId,
    ) -> Result<InvokeHostFunctionSimulationResult> {
        simulate_invoke_host_function_op(
            Rc::new(Snapshot(self.entries.clone())),
            &network_config(),
            &SimulationAdjustmentConfig::default_adjustment(),
            &self.info(),
            function,
            RecordingInvocationAuthMode::Recording(RecordingInvocationAuthParams {
                disable_non_root_auth: true,
                use_address_v2: false,
            }),
            source,
            [1; 32],
            true,
        )
    }

    /// Validate like the transaction queue, then apply in a ledger of its own.
    pub fn submit(&mut self, envelope: TransactionEnvelope) -> Result<[u8; 32]> {
        let TransactionEnvelope::Tx(v1) = &envelope else {
            bail!("only V1 envelopes are supported");
        };
        let tx = v1.tx.clone();
        let hash = sha256(&bytes(&TransactionSignaturePayload {
            network_id: Hash(sha256(PASSPHRASE.as_bytes())),
            tagged_transaction: TransactionSignaturePayloadTaggedTransaction::Tx(tx.clone()),
        })?);
        let source = tx.source_account.clone().account_id();
        self.check_valid(&tx, &source, &hash, &v1.signatures)?;

        self.sequence += 1;
        let resource_fee = match &tx.ext {
            TransactionExt::V1(data) => data.resource_fee,
            TransactionExt::V0 => 0,
        };
        let fee = BASE_FEE * tx.operations.len() as i64 + resource_fee;
        let account = self.account(&source).expect("checked above");
        account.balance -= fee;
        account.seq_num = tx.seq_num.clone();

        let before = self.entries.clone();
        let mut results = vec![];
        let mut returned = None;
        let mut ok = true;
        for op in tx.operations.iter() {
            let from = op
                .source_account
                .clone()
                .map_or(source.clone(), MuxedAccount::account_id);
            let (result, value) = self.apply(&op.body, &from, &tx.ext)?;
            ok &= succeeded(&result);
            returned = value.or(returned);
            results.push(result);
        }
        if !ok {
            self.entries = before;
            returned = None;
        }
        let results = results.try_into()?;
        let receipt = Receipt {
            ledger: self.sequence,
            close_time: self.clock(),
            ok,
            result: TransactionResult {
                fee_charged: fee,
                result: if ok {
                    TransactionResultResult::TxSuccess(results)
                } else {
                    TransactionResultResult::TxFailed(results)
                },
                ext: TransactionResultExt::V0,
            },
            meta: TransactionMeta::V4(TransactionMetaV4 {
                ext: ExtensionPoint::V0,
                tx_changes_before: LedgerEntryChanges(VecM::default()),
                operations: VecM::default(),
                tx_changes_after: LedgerEntryChanges(VecM::default()),
                soroban_meta: returned.map(|value| SorobanTransactionMetaV2 {
                    ext: SorobanTransactionMetaExt::V0,
                    return_value: Some(value),
                }),
                events: VecM::default(),
                diagnostic_events: VecM::default(),
            }),
            envelope,
        };
        self.receipts.insert(hash, receipt);
        Ok(hash)
    }

    fn check_valid(
        &mut self,
        tx: &Transaction,
        source: &AccountId,
        hash: &[u8; 32],
        signatures: &[DecoratedSignature],
    ) -> Result<()> {
        ensure!(!tx.operations.is_empty(), "txMISSING_OPERATION");
        let soroban = |op: &&Operation| matches!(op.body, OperationBody::InvokeHostFunction(_));
        let calls = tx.operations.iter().filter(soroban).count();
        ensure!(
            calls == 0 || tx.operations.len() == 1,
            "txMALFORMED: one contract call only"
        );
        ensure!(
            (calls == 1) == matches!(tx.ext, TransactionExt::V1(_)),
            "txMALFORMED: ext"
        );
        if let Preconditions::Time(bounds) = &tx.cond {
            ensure!(
                bounds.max_time.0 == 0 || now() <= bounds.max_time.0,
                "txTOO_LATE"
            );
        }
        let account = self
            .account(source)
            .ok_or_else(|| anyhow!("txNO_ACCOUNT"))?;
        ensure!(tx.seq_num.0 == account.seq_num.0 + 1, "txBAD_SEQ");
        ensure!(
            account.balance >= i64::from(tx.fee),
            "txINSUFFICIENT_BALANCE"
        );
        let resource_fee = match &tx.ext {
            TransactionExt::V1(data) => data.resource_fee,
            TransactionExt::V0 => 0,
        };
        let minimum = BASE_FEE * tx.operations.len() as i64 + resource_fee;
        ensure!(i64::from(tx.fee) >= minimum, "txINSUFFICIENT_FEE");

        // Every account touched uses its master key alone, as the sandbox accounts do.
        let mut signers: BTreeSet<AccountId> = BTreeSet::from([source.clone()]);
        for op in tx.operations.iter() {
            signers.extend(op.source_account.clone().map(MuxedAccount::account_id));
        }
        ensure!(signatures.len() == signers.len(), "txBAD_AUTH_EXTRA");
        for signer in signers {
            let PublicKey::PublicKeyTypeEd25519(Uint256(raw)) = signer.0;
            let key = VerifyingKey::from_bytes(&raw)?;
            let signed = signatures.iter().any(|s| {
                Signature::from_slice(s.signature.0.as_slice())
                    .is_ok_and(|sig| key.verify_strict(hash, &sig).is_ok())
            });
            ensure!(signed, "txBAD_AUTH");
        }
        Ok(())
    }

    fn apply(
        &mut self,
        body: &OperationBody,
        from: &AccountId,
        ext: &TransactionExt,
    ) -> Result<(OperationResult, Option<ScVal>)> {
        use OperationResultTr as R;
        if self.account(from).is_none() {
            return Ok((OperationResult::OpNoAccount, None));
        }
        let result = match body {
            OperationBody::CreateAccount(op) => {
                let exists = self.entries.contains_key(&account_key(&op.destination));
                let free = self.spendable(from);
                R::CreateAccount(if exists {
                    CreateAccountResult::AlreadyExist
                } else if op.starting_balance < 2 * BASE_RESERVE {
                    CreateAccountResult::LowReserve
                } else if free < op.starting_balance {
                    CreateAccountResult::Underfunded
                } else {
                    self.account(from).expect("exists").balance -= op.starting_balance;
                    self.create_account(&op.destination, op.starting_balance);
                    CreateAccountResult::Success
                })
            }
            OperationBody::SetOptions(op) => {
                let account = self.account(from).expect("exists");
                account.flags =
                    (account.flags & !op.clear_flags.unwrap_or(0)) | op.set_flags.unwrap_or(0);
                R::SetOptions(SetOptionsResult::Success)
            }
            OperationBody::ChangeTrust(op) => R::ChangeTrust(self.change_trust(from, op)?),
            OperationBody::SetTrustLineFlags(op) => {
                R::SetTrustLineFlags(self.set_trust_line_flags(from, op)?)
            }
            OperationBody::Payment(op) => R::Payment(self.payment(from, op)?),
            OperationBody::InvokeHostFunction(op) => {
                let TransactionExt::V1(data) = ext else {
                    bail!("missing resources");
                };
                return self.invoke(from, op, data);
            }
            other => bail!(
                "operation not supported by the test ledger: {}",
                other.name()
            ),
        };
        Ok((OperationResult::OpInner(result), None))
    }

    fn spendable(&mut self, id: &AccountId) -> i64 {
        self.account(id).map_or(0, |a| {
            a.balance - (2 + i64::from(a.num_sub_entries)) * BASE_RESERVE
        })
    }

    fn change_trust(&mut self, from: &AccountId, op: &ChangeTrustOp) -> Result<ChangeTrustResult> {
        let asset = match &op.line {
            ChangeTrustAsset::CreditAlphanum4(a) => Asset::CreditAlphanum4(a.clone()),
            ChangeTrustAsset::CreditAlphanum12(a) => Asset::CreditAlphanum12(a.clone()),
            _ => bail!("trustline type not supported by the test ledger"),
        };
        let line = trust_asset(&asset)?;
        let Some(flags) = self.account(&issuer(&asset)?).map(|a| a.flags) else {
            return Ok(ChangeTrustResult::NoIssuer);
        };
        if let Some(existing) = self.trustline(from, &line) {
            if op.limit < existing.balance {
                return Ok(ChangeTrustResult::InvalidLimit);
            }
            existing.limit = op.limit;
            if op.limit == 0 {
                self.entries.remove(&trust_key(from, &line));
                self.account(from).expect("exists").num_sub_entries -= 1;
            }
            return Ok(ChangeTrustResult::Success);
        }
        if op.limit <= 0 {
            return Ok(ChangeTrustResult::InvalidLimit);
        }
        if self.spendable(from) < BASE_RESERVE {
            return Ok(ChangeTrustResult::LowReserve);
        }
        self.account(from).expect("exists").num_sub_entries += 1;
        let mut line_flags = 0;
        if flags & AccountFlags::RequiredFlag as u32 == 0 {
            line_flags |= TrustLineFlags::AuthorizedFlag as u32;
        }
        if flags & AccountFlags::ClawbackEnabledFlag as u32 != 0 {
            line_flags |= TrustLineFlags::TrustlineClawbackEnabledFlag as u32;
        }
        let data = LedgerEntryData::Trustline(TrustLineEntry {
            account_id: from.clone(),
            asset: line.clone(),
            balance: 0,
            limit: op.limit,
            flags: line_flags,
            ext: TrustLineEntryExt::V0,
        });
        self.put(trust_key(from, &line), data, None);
        Ok(ChangeTrustResult::Success)
    }

    fn set_trust_line_flags(
        &mut self,
        from: &AccountId,
        op: &SetTrustLineFlagsOp,
    ) -> Result<SetTrustLineFlagsResult> {
        if issuer(&op.asset)? != *from {
            return Ok(SetTrustLineFlagsResult::Malformed);
        }
        let revocable =
            self.account(from).expect("exists").flags & AccountFlags::RevocableFlag as u32;
        if op.clear_flags & TrustLineFlags::AuthorizedFlag as u32 != 0 && revocable == 0 {
            return Ok(SetTrustLineFlagsResult::CantRevoke);
        }
        let line = trust_asset(&op.asset)?;
        Ok(match self.trustline(&op.trustor, &line) {
            None => SetTrustLineFlagsResult::NoTrustLine,
            Some(entry) => {
                entry.flags = (entry.flags & !op.clear_flags) | op.set_flags;
                SetTrustLineFlagsResult::Success
            }
        })
    }

    fn payment(&mut self, from: &AccountId, op: &PaymentOp) -> Result<PaymentResult> {
        ensure!(op.amount > 0, "opMALFORMED");
        let to = op.destination.clone().account_id();
        let authorized = TrustLineFlags::AuthorizedFlag as u32;
        if self.account(&to).is_none() {
            return Ok(PaymentResult::NoDestination);
        }
        if op.asset == Asset::Native {
            if self.spendable(from) < op.amount {
                return Ok(PaymentResult::Underfunded);
            }
            self.account(from).expect("exists").balance -= op.amount;
            self.account(&to).expect("exists").balance += op.amount;
            return Ok(PaymentResult::Success);
        }
        let mint = issuer(&op.asset)?;
        let line = trust_asset(&op.asset)?;
        // Core credits the destination first, so a refused receiver is reported first.
        if to != mint {
            match self.trustline(&to, &line) {
                None => return Ok(PaymentResult::NoTrust),
                Some(t) if t.flags & authorized == 0 => return Ok(PaymentResult::NotAuthorized),
                Some(t) if t.limit - t.balance < op.amount => return Ok(PaymentResult::LineFull),
                Some(t) => t.balance += op.amount,
            }
        }
        if *from != mint {
            match self.trustline(from, &line) {
                None => return Ok(PaymentResult::SrcNoTrust),
                Some(t) if t.flags & authorized == 0 => return Ok(PaymentResult::SrcNotAuthorized),
                Some(t) if t.balance < op.amount => return Ok(PaymentResult::Underfunded),
                Some(t) => t.balance -= op.amount,
            }
        }
        Ok(PaymentResult::Success)
    }

    fn invoke(
        &mut self,
        from: &AccountId,
        op: &InvokeHostFunctionOp,
        data: &SorobanTransactionData,
    ) -> Result<(OperationResult, Option<ScVal>)> {
        let config = network_config();
        let budget = Budget::try_from_configs(
            u64::from(data.resources.instructions),
            u64::from(config.tx_memory_limit),
            config.cpu_cost_params,
            config.memory_cost_params,
        )
        .map_err(|e| anyhow!("{e:?}"))?;
        let footprint = &data.resources.footprint;
        let keys: Vec<LedgerKey> = footprint
            .read_only
            .iter()
            .chain(footprint.read_write.iter())
            .cloned()
            .collect();
        let mut inputs = vec![];
        for key in &keys {
            inputs.push(match self.entries.get(key) {
                None => (None, None),
                Some((entry, ttl)) => {
                    let encoded = bytes(entry)?;
                    let size = entry_size_for_rent(&Budget::default(), entry, encoded.len() as u32)
                        .map_err(|e| anyhow!("{e:?}"))?;
                    let meta = ttl.map(|live_until_ledger| TtlLedgerEntryMeta {
                        live_until_ledger,
                        entry_size_for_rent: size,
                    });
                    (Some(encoded), meta)
                }
            });
        }
        let auth = op.auth.iter().map(bytes).collect::<Result<Vec<_>>>()?;
        let mut diagnostics = vec![];
        let outcome = invoke_host_function(
            &budget,
            true,
            bytes(&op.host_function)?,
            bytes(&data.resources)?,
            &[],
            bytes(from)?,
            auth.into_iter(),
            self.info(),
            inputs.into_iter(),
            vec![3; 32],
            &mut diagnostics,
            None,
            Some(self.modules.clone()),
        )
        .map_err(|e| anyhow!("host error: {e:?}"))?;
        let result = |r| OperationResult::OpInner(OperationResultTr::InvokeHostFunction(r));
        let encoded = match outcome.encoded_invoke_result {
            Ok(encoded) => encoded,
            Err(error) => {
                eprintln!(
                    "contract call failed: {:?}, {} of {} instructions",
                    error.error,
                    budget.get_cpu_insns_consumed().unwrap_or_default(),
                    data.resources.instructions
                );
                return Ok((result(InvokeHostFunctionResult::Trapped), None));
            }
        };
        let written: usize = outcome
            .ledger_changes
            .iter()
            .filter(|change| !change.read_only)
            .filter_map(|change| change.encoded_new_value.as_ref().map(Vec::len))
            .sum();
        if written > data.resources.write_bytes as usize {
            eprintln!(
                "contract call wrote {written} bytes, more than the {} it declared",
                data.resources.write_bytes
            );
            return Ok((
                result(InvokeHostFunctionResult::ResourceLimitExceeded),
                None,
            ));
        }
        for change in outcome.ledger_changes {
            let key = LedgerKey::from_xdr(change.encoded_key, Limits::none())?;
            let ttl = change.ttl_change.map(|t| t.new_live_until_ledger);
            if change.read_only {
                if let (Some(entry), Some(ttl)) = (self.entries.get_mut(&key), ttl) {
                    entry.1 = Some(ttl);
                }
            } else if let Some(value) = change.encoded_new_value {
                let mut entry = LedgerEntry::from_xdr(value, Limits::none())?;
                entry.last_modified_ledger_seq = self.sequence;
                self.entries.insert(key, (entry, ttl));
            } else {
                self.entries.remove(&key);
            }
        }
        if let HostFunction::UploadContractWasm(code) = &op.host_function {
            self.modules
                .parse_and_cache_module_simple(&Host::default(), PROTOCOL, code.as_slice())
                .map_err(|e| anyhow!("wasm did not compile: {e:?}"))?;
        }
        let value = ScVal::from_xdr(encoded, Limits::none())?;
        let hash = Hash(sha256(&bytes(&value)?));
        Ok((result(InvokeHostFunctionResult::Success(hash)), Some(value)))
    }
}

fn succeeded(result: &OperationResult) -> bool {
    use OperationResultTr as R;
    let OperationResult::OpInner(inner) = result else {
        return false;
    };
    matches!(
        inner,
        R::CreateAccount(CreateAccountResult::Success)
            | R::SetOptions(SetOptionsResult::Success)
            | R::ChangeTrust(ChangeTrustResult::Success)
            | R::SetTrustLineFlags(SetTrustLineFlagsResult::Success)
            | R::Payment(PaymentResult::Success)
            | R::InvokeHostFunction(InvokeHostFunctionResult::Success(_))
    )
}
