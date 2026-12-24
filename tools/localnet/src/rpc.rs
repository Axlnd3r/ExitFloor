use crate::ledger::{Ledger, PASSPHRASE, PROTOCOL};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use soroban_env_host::xdr::*;
use stellar_strkey::ed25519;

fn b64(value: &impl WriteXdr) -> Result<String> {
    Ok(value.to_xdr_base64(Limits::none())?)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn text<'a>(params: &'a Value, name: &str) -> Result<&'a str> {
    params[name]
        .as_str()
        .ok_or_else(|| anyhow!("missing {name}"))
}

fn header(sequence: u32) -> LedgerHeader {
    LedgerHeader {
        ledger_version: PROTOCOL,
        ledger_seq: sequence,
        ..Default::default()
    }
}

fn close_meta(sequence: u32) -> LedgerCloseMeta {
    LedgerCloseMeta::V2(LedgerCloseMetaV2 {
        ledger_header: LedgerHeaderHistoryEntry {
            header: header(sequence),
            ..Default::default()
        },
        ..Default::default()
    })
}

pub fn friendbot(ledger: &mut Ledger, address: &str) -> Value {
    let funded = ed25519::PublicKey::from_string(address)
        .map_err(|e| anyhow!("{e:?}"))
        .and_then(|k| ledger.friendbot(&AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(k.0)))));
    match funded {
        Ok(()) => json!({"successful": true}),
        Err(e) => json!({"successful": false, "detail": e.to_string()}),
    }
}

pub fn handle(ledger: &mut Ledger, body: &str) -> Value {
    let request: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let method = request["method"].as_str().unwrap_or_default();
    match call(ledger, method, &request["params"]) {
        Ok(result) => json!({"jsonrpc": "2.0", "id": request["id"], "result": result}),
        Err(e) => json!({"jsonrpc": "2.0", "id": request["id"],
            "error": {"code": -32602, "message": e.to_string()}}),
    }
}

fn call(ledger: &mut Ledger, method: &str, params: &Value) -> Result<Value> {
    match method {
        "getNetwork" => Ok(json!({"passphrase": PASSPHRASE, "protocolVersion": PROTOCOL})),
        "getLatestLedger" => Ok(json!({"id": hex(&[0; 32]), "protocolVersion": PROTOCOL,
            "sequence": ledger.sequence, "closeTime": ledger.clock().to_string(),
            "headerXdr": b64(&header(ledger.sequence))?, "metadataXdr": b64(&close_meta(ledger.sequence))?})),
        "getLedgerEntries" => {
            let mut found = vec![];
            for key in params["keys"]
                .as_array()
                .ok_or_else(|| anyhow!("missing keys"))?
            {
                let encoded = key.as_str().unwrap_or_default();
                let key = LedgerKey::from_xdr_base64(encoded, Limits::none())?;
                if let Some((entry, ttl)) = ledger.entries.get(&key) {
                    found.push(json!({"key": encoded, "xdr": b64(&entry.data)?,
                        "lastModifiedLedgerSeq": entry.last_modified_ledger_seq,
                        "liveUntilLedgerSeq": ttl}));
                }
            }
            Ok(json!({"entries": found, "latestLedger": ledger.sequence}))
        }
        "simulateTransaction" => simulate(ledger, text(params, "transaction")?),
        "sendTransaction" => {
            let envelope =
                TransactionEnvelope::from_xdr_base64(text(params, "transaction")?, Limits::none())?;
            let sent = ledger.submit(envelope);
            let base = json!({"latestLedger": ledger.sequence,
                "latestLedgerCloseTime": ledger.clock().to_string()});
            let mut reply = base;
            match sent {
                Ok(hash) => {
                    reply["status"] = json!("PENDING");
                    reply["hash"] = json!(hex(&hash));
                }
                Err(e) => {
                    eprintln!("transaction refused: {e}");
                    reply["status"] = json!("ERROR");
                    reply["hash"] = json!("");
                }
            }
            Ok(reply)
        }
        // Not part of Stellar RPC. Closes empty ledgers, for contracts that count them.
        "skipLedgers" => {
            let count = params["count"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| anyhow!("missing count"))?;
            ledger.sequence += count;
            ledger.skipped += 5 * u64::from(count);
            Ok(json!({"sequence": ledger.sequence}))
        }
        "getTransaction" => transaction(ledger, text(params, "hash")?),
        other => bail!("method not supported by the test ledger: {other}"),
    }
}

fn simulate(ledger: &Ledger, encoded: &str) -> Result<Value> {
    let TransactionEnvelope::Tx(v1) =
        TransactionEnvelope::from_xdr_base64(encoded, Limits::none())?
    else {
        bail!("only V1 envelopes are supported");
    };
    let source = v1.tx.source_account.clone().account_id();
    let Some(OperationBody::InvokeHostFunction(op)) = v1.tx.operations.first().map(|o| &o.body)
    else {
        bail!("transaction is not a contract call");
    };
    let done = ledger.simulate(op.host_function.clone(), &source)?;
    let value = match (&done.invoke_result, &done.transaction_data) {
        (Ok(value), Some(_)) => value,
        (Err(e), _) => {
            return Ok(
                json!({"error": format!("HostError: {:?}", e.error), "events": [],
                "latestLedger": ledger.sequence}),
            )
        }
        _ => bail!("simulation returned no resources"),
    };
    let data = done.transaction_data.as_ref().expect("matched above");
    let auth = done.auth.iter().map(b64).collect::<Result<Vec<_>>>()?;
    Ok(json!({"latestLedger": ledger.sequence, "events": [],
        "minResourceFee": data.resource_fee.to_string(), "transactionData": b64(data)?,
        "results": [{"auth": auth, "xdr": b64(value)?}]}))
}

fn transaction(ledger: &Ledger, hash: &str) -> Result<Value> {
    let base = json!({"latestLedger": ledger.sequence, "latestLedgerCloseTime": ledger.clock().to_string(),
        "oldestLedger": 1, "oldestLedgerCloseTime": "0", "txHash": hash});
    let found = ledger.receipts.iter().find(|(h, _)| hex(*h) == hash);
    let mut reply = base;
    let Some((_, r)) = found else {
        reply["status"] = json!("NOT_FOUND");
        return Ok(reply);
    };
    reply["status"] = json!(if r.ok { "SUCCESS" } else { "FAILED" });
    reply["ledger"] = json!(r.ledger);
    reply["createdAt"] = json!(r.close_time.to_string());
    reply["applicationOrder"] = json!(1);
    reply["feeBump"] = json!(false);
    reply["envelopeXdr"] = json!(b64(&r.envelope)?);
    reply["resultXdr"] = json!(b64(&r.result)?);
    reply["resultMetaXdr"] = json!(b64(&r.meta)?);
    Ok(reply)
}
