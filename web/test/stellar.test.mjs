import {test} from 'node:test';
import assert from 'node:assert/strict';
import {Networks, scValToNative, Account, TransactionBuilder, Keypair} from '@stellar/stellar-sdk/base';
import {address, atoms, qty, key, orderParams, DEMO, actions, args, checkWallet,
  makeTx, verifyEnvelope, submit, simulation, sign} from '../src/stellar.mjs';

const {seller,buyers} = DEMO;
const terms={buyers,requested:1000,floor_atoms:9700000n,expires_at:1000n};
const order={phase:['Funding'],book:{a:['Empty'],b:['Empty'],c:['Empty']},terms};
const open={seller,nonce:'2',terms};
const source=new Account(seller,'20');
const api={getNetwork:async()=>({networkPassphrase:Networks.TESTNET}),getAddress:async()=>({address:seller})};

test('units and order keys never accept floating point or invalid accounts',()=>{
  assert.equal(atoms('0.0000001'),1n);
  assert.equal(atoms('0.97'),9700000n);
  assert.equal(atoms('10000'),100000000000n);
  for (const s of ['1e3','-1','0','0.00000001','10000.1']) assert.throws(()=>atoms(s));
  for (const s of ['0','1.2','1000001','2e2']) assert.throws(()=>qty(s));
  assert.throws(()=>address(seller.slice(0,-1)+'X'));
  assert.throws(()=>key(seller,'0'));
  assert.throws(()=>key(seller,'18446744073709551616'));
  assert.equal(key(seller,'18446744073709551615').nonce,18446744073709551615n);
});
test('named participants and deadlines must match the contract',()=>{
  const fields={seller, nonce:'5',...buyers,requested:'1000',floor:'0.97',minutes:'45'};
  assert.equal(orderParams(fields,100n).terms.expires_at,2800n);
  for(const change of [{b:buyers.a},{c:seller},{minutes:'61'},{minutes:'0'}])
    assert.throws(()=>orderParams({...fields,...change},100n));
  const [k,t]=args('open',open).map(x=>scValToNative(x));
  assert.deepEqual(k,{nonce:2n,seller});
  assert.deepEqual(t,terms);
  assert.deepEqual(args('fund',{...open,slot:0,cap:600,price:9900000n}).slice(1).map(x=>scValToNative(x)),[0,600,9900000n,1000n]);
  assert.deepEqual(args('settle',{...open,plan:{mask:6,out_atoms:7760000000n}}).slice(1).map(x=>scValToNative(x)),[6,7760000000n]);
});
test('state controls depend on the role and network time, including exact expiry',()=>{
  const ctx={seller,order,now:999n};
  assert.deepEqual(actions(ctx,buyers.a),['fund']);
  assert.deepEqual(actions(ctx,seller),['cancel']);
  assert.deepEqual(actions({...ctx,now:1000n},buyers.a),['expire']);
  assert.deepEqual(actions({...ctx,order:{...order,phase:['Sealed']},plan:{}},seller),['settle','cancel']);
  assert.deepEqual(actions({...ctx,order:{...order,phase:['Settled']}},seller),[]);
  assert.deepEqual(actions({...ctx,order:{...order,phase:['Expired'],book:{...order.book,b:['Funded',{remaining_atoms:1n}]}}},seller),['claim:1']);
});
test('a wallet network or account change aborts signing',async()=>{
  await checkWallet(api,seller);
  await assert.rejects(checkWallet(api,buyers.a));
  await assert.rejects(checkWallet({...api,getNetwork:async()=>({networkPassphrase:Networks.PUBLIC})},seller));
});
test('simulation errors are not interpreted as local contract error codes',async()=>{
  await assert.rejects(simulation({simulateTransaction:async()=>({error:'Error(Contract, #11)'})},{}),/simulation/i);
});
test('busy preflight queues are retried only for simulation and with a limit',async()=>{
  let count=0;
  const waits=[];
  const busy={code:-32004,message:'preflight queue full; retry later'};
  const rpc={simulateTransaction:async()=>{if(++count<3) throw busy; return {result:{}}}};
  await simulation(rpc,{},ms=>waits.push(ms));
  assert.equal(count,3);
  assert.deepEqual(waits,[500,1000]);
  count=0;
  rpc.simulateTransaction=async()=>{count++;throw busy};
  await assert.rejects(simulation(rpc,{},()=>{}),/busy/i);
  assert.equal(count,3);
  count=0;
  rpc.simulateTransaction=async()=>{count++;throw Error('unrelated')};
  await assert.rejects(simulation(rpc,{},()=>{}),/unrelated/);
  assert.equal(count,1);
});
test('unsigned or altered transactions cannot be submitted',async()=>{
  const tx=makeTx(source,'open',open);
  assert.throws(()=>verifyEnvelope(tx,{signedTxXdr:tx.toXDR()},seller));
  const signer=Keypair.random();
  const details={...open,seller:signer.publicKey()};
  const another=makeTx(new Account(details.seller,'5'),'open',details);
  another.sign(signer);
  assert.throws(()=>verifyEnvelope(tx,{signedTxXdr:another.toXDR()},seller));
  assert.equal(verifyEnvelope(another,{signedTxXdr:another.toXDR()},details.seller).source,details.seller);
});
test('network acceptance is not final until a ledger confirms it', async()=>{
  const envelope={hash:()=>new Uint8Array(32)};
  const server={sendTransaction:async()=>({status:'PENDING',hash:'0'.repeat(64)}),getTransaction:async()=>({status:'SUCCESS',ledger:22})};
  assert.equal((await submit(server,envelope,()=>{},1)).ledger,22);
  await assert.rejects(submit({...server,getTransaction:async()=>({status:'FAILED'})},envelope,()=>{},1),/failed/i);
  await assert.rejects(submit({...server,getTransaction:async()=>({status:'NOT_FOUND'})},envelope,()=>{},1),/unknown/i);
  await assert.rejects(submit({...server,sendTransaction:async()=>({status:'ERROR'})},envelope,()=>{},1));
  await assert.rejects(submit({...server,sendTransaction:async()=>({status:'PENDING',hash:'other'})},envelope,()=>{},1),/hash/i);
});
test('a test signer exercises the wallet interface without a network submission',async()=>{
  const signer=Keypair.random();
  const id=signer.publicKey();
  const tx=makeTx(new Account(id,'10'),'open',{...open,seller:id});
  const wallet={...api,getAddress:async()=>({address:id}),signTransaction:async(xdr,options)=>{
    assert.equal(options.networkPassphrase,Networks.TESTNET);
    assert.equal(options.address,id);
    const parsed=TransactionBuilder.fromXDR(xdr,Networks.TESTNET);
    parsed.sign(signer);
    return {signerAddress:id,signedTxXdr:parsed.toXDR()};
  }};
  const signed=await sign(wallet,tx,id);
  assert.equal(signed.signatures.length,1);
  assert.deepEqual(signed.hash(),tx.hash());
  await assert.rejects(sign({...wallet,signTransaction:async()=>({error:'rejected'})},tx,id));
  await assert.rejects(sign({...wallet,signTransaction:async()=>{
    const other=makeTx(new Account(id,'10'),'cancel',{...open,seller:id});
    other.sign(signer);
    return {signerAddress:id,signedTxXdr:other.toXDR()};
  }},tx,id),/differs/);
});
test('all contract actions can be built and parsed using the Stellar SDK',()=>{
  const p={...open,size:800,slot:1,cap:400,price:9800000n,plan:{mask:6,out_atoms:7760000000n}};
  for(const method of ['pair','reserves','order','open','fund','quote','seal','preview','settle','cancel','expire','claim']){
    const tx=makeTx(new Account(seller,'1'),method,p);
    const parsed=TransactionBuilder.fromXDR(tx.toXDR(),Networks.TESTNET);
    assert.equal(parsed.operations.length,1);
    assert.equal(parsed.operations[0].type,'invokeHostFunction');
    assert.deepEqual(parsed.hash(),tx.hash());
  }
});
