// Accounts that exist only for one run on a real network. The page creates every key, funds
// the accounts through Friendbot and signs for all of them. No key is stored.
import {Account, Asset, Keypair, Networks, Operation, TransactionBuilder, hash, scValToNative,
  xdr} from '@stellar/stellar-sdk/base';
import {Server, assembleTransaction} from '@stellar/stellar-sdk/rpc';

export const networkPassphrase=Networks.TESTNET;
export const FEE='10000';
const PATIENCE=20;

export const digest=bytes=>[...hash(bytes)].map(byte=>byte.toString(16).padStart(2,'0')).join('');

// The public testnet, or tools/localnet at the address `local`. That one closes ledgers on
// request, so nobody has to wait for them.
export function network(local){
  if(!local) return {rpc:new Server('https://soroban-testnet.stellar.org',{timeout:15000}),friendbot:'https://friendbot.stellar.org/'};
  const skip=count=>fetch(local,{method:'POST',body:JSON.stringify({jsonrpc:'2.0',id:1,method:'skipLedgers',params:{count}})});
  return {rpc:new Server(local,{allowHttp:true}),friendbot:local+'/',pause:10,skip,tick:left=>skip(Math.min(left,50))};
}

// One lost answer must not end a run of twenty minutes. Every call here may be repeated:
// reads change nothing, and a signed transaction can enter the ledger only once.
const CALLS=['getLatestLedger','getAccount','getLedgerEntries','simulateTransaction','sendTransaction','getTransaction'];
const BUSY=-32004;
const lost=error=>error instanceof TypeError || error?.code===BUSY || /timeout|timed out|network error|status code (429|5\d\d)/i.test(error?.message);
export function steady(rpc,pause){
  return Object.fromEntries(CALLS.map(name=>[name,async(...args)=>{
    for(let attempt=1;;attempt++){
      try{return await rpc[name](...args)}
      catch(error){if(!lost(error) || attempt===PATIENCE) throw error}
      await new Promise(resolve=>setTimeout(resolve,pause));
    }
  }]));
}

// Send once, then poll. The caller decides what a FAILED receipt means.
export async function broadcast(rpc,signed,onHash=()=>{},tries=40,pause=1500){
  const sent=await rpc.sendTransaction(signed);
  if(!['PENDING','DUPLICATE'].includes(sent.status) || !sent.hash) throw Error('The network did not accept the transaction.');
  const expected=[...signed.hash()].map(byte=>byte.toString(16).padStart(2,'0')).join('');
  if(sent.hash!==expected) throw Error('The network answered with another transaction.');
  onHash(expected);
  for(let i=0;i<tries;i++){
    if(i) await new Promise(resolve=>setTimeout(resolve,pause));
    const receipt=await rpc.getTransaction(expected);
    if(['SUCCESS','FAILED'].includes(receipt.status)) return receipt;
  }
  throw Error('The final status is unknown. Look up the transaction before you try again.');
}

export class Sandbox{
  constructor({rpc,friendbot,roles,onStep=()=>{},pause=1500}){
    Object.assign(this,{rpc:steady(rpc,pause),friendbot,roles,onStep,pause});
    this.keys=Object.fromEntries(roles.map(role=>[role,Keypair.random()]));
    this.accounts={};
    this.ledger=0;
  }
  id(role){return this.keys[role].publicKey()}
  assets(issuer,cash){
    this.base=new Asset('tBILL',issuer);
    this.quote=new Asset('tUSD',cash);
  }

  async step(name,title,work){
    const report=(state,extra)=>this.onStep({name,title,state,...extra});
    report('running');
    try{
      const {hash,note,refused,value}=await work(hash=>report('running',{hash}));
      report(refused?'refused':'done',{hash,note,ledger:this.ledger||undefined});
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
      throw Object.assign(Error(`The contract refused the call${code?` with code ${code}`:''}.`),{refused:true});
    }
    return result;
  }
  async soroban(raw,role,onHash){
    return this.sendCall(raw,await this.simulated(raw),role,onHash);
  }
  async sendCall(raw,simulation,role,onHash,wanted){
    const {hash,receipt}=await this.send(assembleTransaction(raw,simulation).build(),[role],onHash,wanted);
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
  // One account gets test money from Friendbot and creates the others.
  async fund(role){
    await this.step(`fund-${role}`,'Create throwaway accounts',async()=>{
      const reply=await fetch(`${this.friendbot}?addr=${this.id(role)}`,{signal:AbortSignal.timeout(30000)});
      if(!reply.ok) throw Error('Friendbot did not fund the account. Wait a minute and try again.');
      return {note:`Friendbot paid the fees. ${this.roles.length} new accounts, and no key is stored.`};
    });
  }
}
