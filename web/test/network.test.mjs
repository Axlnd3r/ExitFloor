import {test} from 'node:test';
import assert from 'node:assert/strict';
import {broadcast, steady} from '../src/sandbox.mjs';

const hash='ab'.repeat(32), signed={hash:()=>new Uint8Array(32).fill(0xab)};
const rpc={sendTransaction:async()=>({status:'PENDING',hash}),getTransaction:async()=>({status:'SUCCESS',ledger:22})};

test('a transaction counts only once a ledger confirms it',async()=>{
  const seen=[];
  assert.equal((await broadcast(rpc,signed,h=>seen.push(h),1)).ledger,22);
  assert.deepEqual(seen,[hash]);
  assert.equal((await broadcast({...rpc,getTransaction:async()=>({status:'FAILED'})},signed,()=>{},1)).status,'FAILED');
  await assert.rejects(broadcast({...rpc,getTransaction:async()=>({status:'NOT_FOUND'})},signed,()=>{},2,1),/unknown/);
  await assert.rejects(broadcast({...rpc,sendTransaction:async()=>({status:'ERROR'})},signed),/not accept/);
  await assert.rejects(broadcast({...rpc,sendTransaction:async()=>({status:'PENDING',hash:'other'})},signed),/another transaction/);
});
test('a lost or busy answer is asked for again, a refusal is not',async()=>{
  const failures=[new TypeError('fetch failed'),new Error('timeout of 15000ms exceeded'),{code:-32004,message:'busy'},
    new Error('Request failed with status code 503')];
  let asked=0;
  const flaky=steady({getLatestLedger:async()=>{asked++;if(failures.length) throw failures.shift();return {sequence:7}}},1);
  assert.equal((await flaky.getLatestLedger()).sequence,7);
  assert.equal(asked,5);
  let sent=0;
  const strict=steady({sendTransaction:async()=>{sent++;throw new Error('Request failed with status code 400')}},1);
  await assert.rejects(strict.sendTransaction(),/400/);
  assert.equal(sent,1);
  await assert.rejects(steady({getAccount:async()=>{throw new TypeError('offline')}},0).getAccount(),/offline/);
});
