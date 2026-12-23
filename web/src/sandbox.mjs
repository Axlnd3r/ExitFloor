// A complete sale on a real network with accounts that exist only for this run.
// The page creates every key, funds the accounts through Friendbot, deploys a fresh
// instance of the published ExitFloor Wasm and plays all five roles. No key is stored.
import {Account, Address, Asset, AuthRequiredFlag, AuthRevocableFlag, Contract, Keypair, Networks,
  Operation, TransactionBuilder, hash, scValToNative, xdr} from '@stellar/stellar-sdk/base';
import {assembleTransaction} from '@stellar/stellar-sdk/rpc';
import {broadcast, makeTx, slots} from './stellar.mjs';
import {bids, floorPrice, holding, money, quote, route} from './quote.mjs';

export const WASM_HASH='3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2';
export const FRIENDBOT='https://friendbot.stellar.org/';
export const networkPassphrase=Networks.TESTNET;
const BUYER_CASH='2000';
export const FEE='10000';
const PATIENCE=20;
// Codes from contracts/exitfloor/src/error.rs that this walkthrough provokes on purpose.
const REFUSALS={16:'UnsafeSize',18:'RouteChanged'};

const decimal=atoms=>money(atoms).replaceAll(',','');
const hex=text=>Uint8Array.from(text.match(/../g),byte=>parseInt(byte,16));
export const digest=bytes=>[...hash(bytes)].map(byte=>byte.toString(16).padStart(2,'0')).join('');

export class Sandbox{
  // `code` is the contract's Wasm. It is sent only if the network has lost it, as testnet
  // does when it resets.
  constructor({rpc,friendbot=FRIENDBOT,code,wasmHash=code?digest(code):WASM_HASH,onStep=()=>{},pause=1500,
    roles=['issuer','cash','seller',...slots]}){
    Object.assign(this,{rpc,friendbot,code,wasmHash,onStep,pause});
    this.keys=Object.fromEntries(roles.map(role=>[role,Keypair.random()]));
    this.base=new Asset('tBILL',this.id('issuer'));
    this.quote=new Asset('tUSD',this.id('cash'));
    this.accounts={};
    this.ledger=0;
  }
  id(role){return this.keys[role].publicKey()}

  async step(name,title,work){
    const report=(state,extra)=>this.onStep({name,title,state,...extra});
    report('running');
    try{
      const {hash,note,refused,value}=await work(hash=>report('running',{hash}));
      report(refused?'refused':'done',{hash,note});
      return value;
    }catch(error){
      report('failed',{note:error.message});
      throw error;
    }
  }

  // The public RPC is several nodes behind one address, and a node can lag by a ledger.
  // Repeat a question until `ready` accepts the answer.
  async patiently(ask,ready){
    for(let attempt=1;;attempt++){
      const answer=await ask();
      if(ready(answer) || attempt===PATIENCE) return answer;
      await new Promise(resolve=>setTimeout(resolve,this.pause));
    }
  }
  // Read each sequence number once, then count locally. Every key signs only here.
  async source(role){
    if(!this.accounts[role]){
      const missing=error=>{if(/not found/i.test(error.message)) return null; throw error};
      const found=await this.patiently(()=>this.rpc.getAccount(this.id(role)).catch(missing),Boolean);
      if(!found) throw Error('A new account did not appear on the network.');
      this.accounts[role]=new Account(found.accountId(),found.sequenceNumber());
    }
    return this.accounts[role];
  }
  async send(tx,signers,onHash,wanted='SUCCESS'){
    tx.sign(...signers.map(role=>this.keys[role]));
    // The same signed envelope can enter the ledger only once, so offering it again is safe.
    const waiting=r=>r.status==='TRY_AGAIN_LATER' ||
      (r.status==='ERROR' && r.errorResult?.toJson().result==='tx_bad_seq');
    const rpc={
      sendTransaction:signed=>this.patiently(()=>this.rpc.sendTransaction(signed),r=>!waiting(r)),
      getTransaction:id=>this.rpc.getTransaction(id),
    };
    let hash;
    const receipt=await broadcast(rpc,tx,h=>{hash=h;onHash(h)},40,this.pause);
    if(receipt.status!==wanted) throw Error(`Expected ${wanted} but the ledger recorded ${receipt.status}.`);
    this.ledger=Math.max(this.ledger,receipt.ledger);
    return {hash,receipt};
  }
  // One or more classic operations. `signers[0]` pays the fee.
  async classic(operations,signers,onHash,wanted){
    const builder=new TransactionBuilder(await this.source(signers[0]),{fee:FEE,networkPassphrase});
    operations.forEach(operation=>builder.addOperation(operation));
    return this.send(builder.setTimeout(120).build(),signers,onHash,wanted);
  }
  async simulated(tx){
    const result=await this.patiently(()=>this.rpc.simulateTransaction(tx),r=>r.latestLedger>=this.ledger);
    if(result.error){
      const code=/Error\(Contract, #(\d+)\)/.exec(result.error)?.[1];
      const error=Error(`The contract refused the call${code?` with code ${code}`:''}.`);
      error.refused=true;
      error.refusal=REFUSALS[code];
      throw error;
    }
    return result;
  }
  async soroban(raw,role,onHash){
    const tx=assembleTransaction(raw,await this.simulated(raw)).build();
    const {hash,receipt}=await this.send(tx,[role],onHash);
    return {hash,value:receipt.returnValue && scValToNative(receipt.returnValue)};
  }
  async deploy(operation,role,onHash){
    const raw=new TransactionBuilder(await this.source(role),{fee:FEE,networkPassphrase})
      .addOperation(operation).setTimeout(120).build();
    return this.soroban(raw,role,onHash);
  }
  // Make sure the network has this Wasm. Returns the upload's transaction, or nothing.
  async install(code,role){
    const key=xdr.LedgerKey.contractCode(new xdr.LedgerKeyContractCode({hash:hash(code)}));
    const {entries,latestLedger}=await this.rpc.getLedgerEntries(key);
    if(entries[0]?.liveUntilLedgerSeq>latestLedger) return;
    return (await this.deploy(Operation.uploadContractWasm({wasm:code}),role,()=>{})).hash;
  }
  async call(role,method,p,onHash){
    return this.soroban(
      makeTx(await this.source(role),method,{...this.order,...p},this.contract,FEE),role,onHash);
  }
  async read(method,p){
    const tx=makeTx(new Account(this.id('seller'),'0'),method,{...this.order,...p},this.contract);
    return scValToNative((await this.simulated(tx)).result.retval);
  }
  // Ask the contract for something it must refuse. Nothing is signed or sent.
  async mustRefuse(method,p,expected){
    try{await this.read(method,p)}
    catch(error){if(error.refusal===expected) return expected; throw error}
    throw Error(`The contract accepted a call it should refuse: ${method}.`);
  }

  async fund(){
    await this.step('fund','Create throwaway accounts',async()=>{
      const reply=await fetch(`${this.friendbot}?addr=${this.id('issuer')}`,{signal:AbortSignal.timeout(30000)});
      if(!reply.ok) throw Error('Friendbot did not fund the account. Wait a minute and try again.');
      return {note:`Friendbot paid the fees. ${this.count()} new accounts, keys held only here.`};
    });
  }
  count(){return ['Six','Seven','Eight','Nine'][Object.keys(this.keys).length-6]}

  async setUp(){
    const cash=this.id('cash');
    await this.fund();
    const holders=['seller',...slots];
    await this.step('assets','Issue a gated asset and approve three buyers',async onHash=>{
      const authorize=role=>Operation.setTrustLineFlags({trustor:this.id(role),asset:this.base,flags:{authorized:true}});
      const {hash}=await this.classic([
        ...['cash',...holders].map(role=>Operation.createAccount({destination:this.id(role),startingBalance:'500'})),
        Operation.setOptions({setFlags:AuthRequiredFlag|AuthRevocableFlag}),
        ...holders.flatMap(role=>[this.base,this.quote].map(asset=>Operation.changeTrust({asset,source:this.id(role)}))),
        ...holders.map(authorize),
        Operation.payment({destination:this.id('seller'),asset:this.base,amount:String(holding)}),
        ...slots.map(role=>Operation.payment({destination:this.id(role),asset:this.quote,amount:BUYER_CASH,source:cash})),
      ],['issuer','cash',...holders],onHash);
      return {hash,note:`Holding tBILL needs issuer approval. The seller owns ${holding.toLocaleString('en-US')}.`};
    });
    await this.step('contract','Deploy a fresh ExitFloor for this pair',async onHash=>{
      await Promise.all([[this.base,'issuer'],[this.quote,'cash']].map(([asset,role])=>
        this.deploy(Operation.createStellarAssetContract({asset}),role,()=>{})));
      if(this.code) await this.install(this.code,'seller');
      const {hash,value}=await this.deploy(Operation.createCustomContract({
        address:Address.fromString(this.id('seller')),wasmHash:hex(this.wasmHash),
        constructorArgs:[this.base,this.quote].map(asset=>
          Address.fromString(asset.contractId(networkPassphrase)).toScVal()),
      }),'seller',onHash);
      this.contract=new Contract(value);
      return {hash,note:`Same Wasm as the published contract. New address ${value.slice(0,6)}…${value.slice(-6)}.`};
    });
  }

  async sell(revoked='a'){
    const now=BigInt((await this.rpc.getLatestLedger()).closeTime);
    const terms={buyers:Object.fromEntries(slots.map(s=>[s,this.id(s)])),
      requested:holding,floor_atoms:floorPrice,expires_at:now+1800n};
    this.order={seller:this.id('seller'),nonce:'1',terms};
    await this.step('open',`Open a sale at ${money(floorPrice)} tUSD or better`,async onHash=>
      ({hash:(await this.call('seller','open',{},onHash)).hash,note:'Three named buyers. No tokens move yet.'}));
    for(const [i,{slot,cap,price}] of bids.entries())
      await this.step('bid'+slot,`Buyer ${slot} deposits a bid`,async onHash=>{
        const {hash,value}=await this.call(slots[i],'fund',{slot:i,cap,price},onHash);
        return {hash,note:`${cap} tBILL at ${money(price)}. ${money(value)} tUSD now in escrow.`};
      });
    const {q_max:size}=await this.read('quote');
    await this.step('unsafe',`Ask the contract to sell ${size+1}`,async()=>{
      const reason=await this.mustRefuse('seal',{size:size+1},'UnsafeSize');
      return {refused:true,note:`${reason}. Losing buyer A would push the average below the floor.`};
    });
    await this.step('seal',`Lock ${size} tBILL`,async onHash=>
      ({hash:(await this.call('seller','seal',{size},onHash)).hash,note:'The largest size that survives losing any one buyer.'}));
    const before=await this.read('preview');

    const name=revoked.toUpperCase(), index=slots.indexOf(revoked);
    await this.step('revoke',`Issuer withdraws buyer ${name}’s approval`,async onHash=>{
      const {hash}=await this.classic([Operation.setTrustLineFlags({trustor:this.id(revoked),
        asset:this.base,flags:{authorized:false}})],['issuer'],onHash);
      return {hash,note:`${name} can no longer receive tBILL.`};
    });
    await this.step('batch','The same sale as a plain batch, without ExitFloor',async onHash=>{
      const hash=await this.plainBatch(index,onHash);
      return {hash,refused:true,note:`Failed on the ledger. ${name} is not authorized, so nothing was sold.`};
    });
    await this.step('stale','Replay the route agreed before the change',async()=>{
      const reason=await this.mustRefuse('settle',{plan:before},'RouteChanged');
      return {refused:true,note:`${reason}. The seller has to approve the new route first.`};
    });
    const plan=await this.read('preview');
    const local=route(size,plan.mask);
    if(plan.out_atoms!==local.total || plan.out_atoms<quote(size).floor)
      throw Error('The contract route does not match the published pricing rule.');
    await this.step('settle','Settle with the buyers who remain',async onHash=>{
      const {hash}=await this.call('seller','settle',{plan},onHash);
      const sold=slots.filter(s=>plan.fills[s]).map(s=>`${s.toUpperCase()} ${plan.fills[s]}`).join(', ');
      return {hash,note:`${sold}. The seller received ${money(plan.out_atoms)} tUSD in one transaction.`};
    });
    let refunded=0n;
    for(const [i,s] of slots.entries()){
      if(!local.refunds[i]) continue;
      await this.step('claim'+s,`Buyer ${s.toUpperCase()} takes back unused cash`,async onHash=>{
        const {hash,value}=await this.call(s,'claim',{slot:i},onHash);
        refunded+=value;
        return {hash,note:`${money(value)} tUSD returned.`};
      });
    }
    const [order,reserves]=await Promise.all([this.read('order'),this.read('reserves')]);
    if(order.phase[0]!=='Settled' || reserves.owed_atoms!==0n || reserves.balance_atoms!==0n)
      throw Error('The escrow did not end at zero.');
    return {contract:this.contract.contractId(),size,out:plan.out_atoms,floor:floorPrice,
      average:plan.out_atoms/BigInt(size),kept:holding-size,refunded,revoked:name};
  }

  // Deliver the whole holding to the two best bids with ordinary payments, all or nothing.
  async plainBatch(index,onHash){
    const legs=route(holding,7).units.map((units,i)=>({units,i})).filter(leg=>leg.units);
    if(!legs.some(leg=>leg.i===index)) throw Error('The comparison needs a buyer that the batch would use.');
    const {hash,receipt}=await this.classic(legs.flatMap(({units,i})=>[
      Operation.payment({source:this.id('seller'),destination:this.id(slots[i]),asset:this.base,amount:String(units)}),
      Operation.payment({source:this.id(slots[i]),destination:this.id('seller'),asset:this.quote,
        amount:decimal(BigInt(units)*bids[i].price)}),
    ]),['cash','seller',...legs.map(leg=>slots[leg.i])],onHash,'FAILED');
    const legsResult=receipt.resultXdr.toJson().result.tx_failed ?? [];
    if(!legsResult.some(leg=>leg.op_inner?.payment==='not_authorized')) throw Error('The batch failed for an unexpected reason.');
    return hash;
  }

  async run(revoked){
    await this.setUp();
    return this.sell(revoked);
  }
}
