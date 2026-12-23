import {Account, Contract, Keypair, Networks, StrKey, TransactionBuilder,
  nativeToScVal, scValToNative} from '@stellar/stellar-sdk/base';
import {Server, assembleTransaction} from '@stellar/stellar-sdk/rpc';

export const ID='CCGG5AOZOTPHTLOCAJ4YJYXQNGF7KYLQHH5RA6IN3Y7VSQVWXEKAQZVA';
export const PAIR={
  base:'CAF5CDJ4A35NF743MJXSQB3H5JLMYBW5CIST5GGB3P32MQGRQ27CJJHN',
  quote:'CBKMVV56SPG3WYVSTEUWP7FUFUBG3PD5P3CU5O4P34EBNKMCTPNTNMJ2',
};
export const DEMO={
  seller:'GD54QJNYNBXIRFS6BOVUM7OEIWCKFNOTWBFIO7P5AWNBGLUESTDLZD3T',
  nonce:'1',
  buyers:{
    a:'GDAE7WP4RUJ6NKH5QUMPVHUXPCECEEB6OAQ2NFLKHI3E7QS4B4QNV4DR',
    b:'GCMLD72W6N5SSJJWTIVLCSGPMML4AMHC7AZLAPYZZKQVNAQHBVHC7OPS',
    c:'GDWZZJJRWO34J6IFLQRVIIM27WGE2FYZXCQPRHU6WE7HBGBWQLZRFBKS',
  },
};
export const slots=['a','b','c'];
export const server = new Server('https://soroban-testnet.stellar.org',{timeout:15000});
const networkPassphrase=Networks.TESTNET;
const contract=new Contract(ID);
function requireThat(ok,message){if(!ok) throw new Error(message)}
export function address(input){
  const value=String(input).trim();
  requireThat(StrKey.isValidEd25519PublicKey(value),'Enter a valid Stellar account address starting with G.');
  return value;
}
export function qty(value){
  requireThat(/^[1-9]\d{0,6}$/.test(value) && Number(value)<=1000000,'Use 1 to 1,000,000 whole tBILL.');
  return Number(value);
}
export function atoms(value){
  const v=String(value).trim();
  const msg='Use a positive price up to 10,000 with at most seven decimal places.';
  requireThat(/^\d{1,5}(\.\d{1,7})?$/.test(v),msg);
  const [left,right='']=v.split('.');
  const price=BigInt(left)*10000000n+BigInt(right.padEnd(7,'0'));
  requireThat(price>0n && price<=100000000000n,msg);
  return price;
}
export function key(seller,nonce){
  requireThat(/^[1-9]\d{0,19}$/.test(nonce) && BigInt(nonce)<2n**64n,'Enter an order number from 1 to 18446744073709551615.');
  return {seller:address(seller),nonce:BigInt(nonce)};
}
export function orderParams(fields,now){
  const id=key(fields.seller,fields.nonce);
  const buyers=Object.fromEntries(slots.map(k=>[k,address(fields[k])]));
  requireThat(new Set([id.seller,...Object.values(buyers)]).size===4,'The seller and three buyers must all be different.');
  requireThat(/^[1-9]\d?$/.test(fields.minutes) && Number(fields.minutes)<=60,'Choose a deadline between 1 and 60 minutes.');
  return {...id,terms:{buyers,requested:qty(fields.requested),floor_atoms:atoms(fields.floor),
    expires_at:BigInt(now)+BigInt(fields.minutes)*60n}};
}

const val=(v,type)=>nativeToScVal(v,{type});
const record=obj=>val(obj,Object.fromEntries(Object.keys(obj).map(k=>[k,['symbol',null]])));
export function args(method,p={}){
  if(['pair','reserves'].includes(method)) return [];
  const id=key(p.seller,p.nonce);
  const k=record({seller:val(id.seller,'address'),nonce:val(id.nonce,'u64')});
  const t=p.terms;
  switch(method){
    case 'open':return [k,record({
      buyers:record(Object.fromEntries(slots.map(s=>[s,val(t.buyers[s],'address')]))),
      requested:val(t.requested,'u32'),floor_atoms:val(t.floor_atoms,'i128'),expires_at:val(t.expires_at,'u64')
    })];
    case 'fund':return [k,val(p.slot,'u32'),val(p.cap,'u32'),val(p.price,'i128'),val(t.expires_at,'u64')];
    case 'seal':return [k,val(p.size,'u32')];
    case 'settle':return [k,val(p.plan.mask,'u32'),val(p.plan.out_atoms,'i128')];
    case 'claim':return [k,val(p.slot,'u32')];
    case 'order':case 'quote':case 'preview':case 'expire':case 'cancel':return [k];
    default:throw new Error('Unsupported action.');
  }
}

export function makeTx(account,method,p,target=contract,fee='100'){
  return new TransactionBuilder(account,{fee,networkPassphrase})
    .addOperation(target.call(method,...args(method,p))).setTimeout(120).build();
}
const delay=ms=>new Promise(resolve=>setTimeout(resolve,ms));
export async function simulation(rpc,tx,wait=delay){
  let result;
  // Only retry a preflight rejection. Never replay a signed transaction.
  for(let attempt=0;attempt<3;attempt++){
    try{
      result=await rpc.simulateTransaction(tx);
      break;
    }catch(error){
      if(error?.code!==-32004) throw error;
      if(attempt===2) throw Error('Stellar Testnet is busy. Wait a few seconds and refresh.');
      await wait(500*(attempt+1));
    }
  }
  requireThat(!result.error && result.result,'Testnet simulation failed. Refresh the order and check permissions, balances, trustlines and deadline.');
  requireThat(!result.restorePreamble,'Archived data needs restoration. Use the recorded transaction links for historical evidence.');
  return result;
}
export async function inspect(method,p,rpc=server){
  const tx=makeTx(new Account(DEMO.seller,'0'),method,p);
  return scValToNative((await simulation(rpc,tx)).result.retval);
}
async function matchPair(rpc){
  const pair=await inspect('pair',{},rpc);
  requireThat(pair.base===PAIR.base && pair.quote===PAIR.quote,'The deployed asset pair does not match the testnet record.');
}
export async function readOrder(id,rpc=server){
  const valid=key(id.seller,id.nonce);
  const [ledger,order]=await Promise.all([rpc.getLatestLedger(),inspect('order',valid,rpc),matchPair(rpc)]);
  requireThat(order,'Order unavailable. Check the seller and number, or use the historical testnet links.');
  const ctx={...valid,order,now:BigInt(ledger.closeTime),ledger:ledger.sequence};
  if(ctx.now<order.terms.expires_at){
    const phase=order.phase[0];
    try{
      if(phase==='Sealed') ctx.plan=await inspect('preview',valid,rpc);
      if(phase==='Funding' && slots.every(s=>order.book[s][0]==='Funded'))
        ctx.quote=await inspect('quote',valid,rpc);
    }catch(e){ctx.warning=e.message}
  }
  return ctx;
}

export function actions({order,seller,now,plan,quote},user){
  if(!user) return [];
  const phase=order.phase[0];
  if(['Settled','Expired','Cancelled'].includes(phase))
    return slots.flatMap((s,i)=>order.book[s][1]?.remaining_atoms>0n ? ['claim:'+i] : []);
  if(!['Funding','Sealed'].includes(phase)) return [];
  if(now>=order.terms.expires_at) return ['expire'];
  if(user===seller){
    if(phase==='Sealed' && plan) return ['settle','cancel'];
    if(phase==='Funding' && quote?.q_max>0) return ['seal','cancel'];
    return ['cancel'];
  }
  const s=slots.find(k=>order.terms.buyers[k]===user);
  return phase==='Funding' && s && order.book[s][0]==='Empty'?['fund']:[];
}

export async function checkWallet(wallet,account){
  const network=await wallet.getNetwork();
  requireThat(!network.error && network.networkPassphrase===networkPassphrase,
    'Switch your wallet to Stellar Testnet and reconnect.');
  const current=await wallet.getAddress();
  requireThat(!current.error && address(current.address)===account,'Wallet account changed. Reconnect and review again.');
}
export async function prepare(method,p,user,rpc=server){
  requireThat(['open','fund','seal','settle','cancel','expire','claim'].includes(method),'Unsupported action.');
  await matchPair(rpc);
  const source=await rpc.getAccount(address(user));
  requireThat(source.accountId()===user,'Unexpected transaction source.');
  const raw=makeTx(source,method,p);
  const response=await simulation(rpc,raw);
  const result=scValToNative(response.result.retval);
  const tx=assembleTransaction(raw,response).build();
  requireThat(BigInt(tx.fee)<=1000000n,'Fee exceeds the 0.1 test XLM limit. Review the network state.');
  return {tx,result};
}
export function verifyEnvelope(tx,response,user){
  requireThat(!response.error && response.signedTxXdr,'Wallet declined or did not sign.');
  requireThat(!response.signerAddress || response.signerAddress===user,'Unexpected wallet signer.');
  const signed=TransactionBuilder.fromXDR(response.signedTxXdr,networkPassphrase);
  const hash=tx.hash();
  requireThat(signed.source===user && tx.source===user && signed.hash().every((v,i)=>v===hash[i]),
    'The signed transaction differs from the reviewed transaction.');
  const signer=Keypair.fromPublicKey(user);
  requireThat(signed.signatures.some(s=>signer.verify(hash,s.signature)),
    'Missing account signature. Use a single-key testnet wallet.');
  return signed;
}
export async function sign(wallet,tx,user){
  await checkWallet(wallet,user);
  requireThat(BigInt(tx.timeBounds.maxTime)>BigInt(Math.floor(Date.now()/1000)),'Preview expired. Review again.');
  const response=await wallet.signTransaction(tx.toXDR(),{address:user,networkPassphrase});
  await checkWallet(wallet,user);
  return verifyEnvelope(tx,response,user);
}

// Send once, then poll. The caller decides what a FAILED receipt means.
export async function broadcast(rpc,signed,onHash=()=>{},tries=16,pause=2000){
  const r=await rpc.sendTransaction(signed);
  requireThat(['PENDING','DUPLICATE'].includes(r.status) && r.hash,
    'The network did not accept the transaction. Refresh before another attempt.');
  const hash=[...signed.hash()].map(byte=>byte.toString(16).padStart(2,'0')).join('');
  requireThat(r.hash===hash,'Network hash did not match the signed transaction.');
  onHash(hash);
  for(let i=0;i<tries;i++){
    if(i) await delay(pause);
    const receipt=await rpc.getTransaction(r.hash);
    if(['SUCCESS','FAILED'].includes(receipt.status)) return receipt;
  }
  throw new Error('Final status unknown. Check the hash before retrying.');
}
export async function submit(rpc,signed,onHash,tries){
  const receipt=await broadcast(rpc,signed,onHash,tries);
  requireThat(receipt.status==='SUCCESS','Transaction failed on testnet. Inspect the transaction and refresh.');
  return receipt;
}
