// The browser's live sale against tools/localnet, which runs the compiled contract in the
// Soroban host. Started by scripts/e2e.sh, which provides the two paths below.
import {after, before, test} from 'node:test';
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {Server} from '@stellar/stellar-sdk/rpc';
import {Sandbox} from '../src/sandbox.mjs';

const {EXITFLOOR_LOCALNET_BIN:binary,EXITFLOOR_WASM_DIR:folder}=process.env;
if(!binary || !folder) throw Error('Run scripts/e2e.sh from the repository root.');
let ledger, network;
before(async()=>{
  ledger=spawn(binary,[`${folder}/exitfloor.wasm`,'8017'],{stdio:['ignore','pipe','ignore']});
  const [line]=await once(ledger.stdout,'data');
  network=JSON.parse(line);
});
after(()=>ledger.kill());

const server=()=>new Server(network.rpc,{allowHttp:true});
const sale=async(revoked,rpc=server())=>{
  const steps=new Map();
  const box=new Sandbox({rpc,friendbot:network.rpc+'/',
    wasmHash:network.wasmHash,pause:10,onStep:s=>steps.set(s.name,s)});
  return {result:await box.run(revoked),steps,box};
};
const statusOf=async hash=>(await server().getTransaction(hash)).status;

test('losing the best bidder still sells 800 units at the floor',async()=>{
  const {result,steps}=await sale('a');
  assert.equal(result.size,800);
  assert.equal(result.out,7760000000n);
  assert.equal(result.average,9700000n);
  assert.equal(result.refunded,7860000000n);           // A 594 and C 192, B nothing
  assert.equal(steps.get('claimb'),undefined);
  assert.match(steps.get('unsafe').note,/^UnsafeSize/);
  assert.match(steps.get('stale').note,/^RouteChanged/);
});
test('losing the second bidder pays more than the worst case',async()=>{
  const {result}=await sale('b');
  assert.equal(result.size,800);
  assert.equal(result.out,7860000000n);
  assert.equal(result.refunded,7760000000n);           // B 392 and C 384
});
test('the plain batch is a real failed transaction and the settlement a real success',async()=>{
  const {steps}=await sale('a');
  assert.equal(await statusOf(steps.get('batch').hash),'FAILED');
  assert.equal(await statusOf(steps.get('settle').hash),'SUCCESS');
});
test('the comparison refuses a buyer that the plain batch would never use',async()=>{
  await assert.rejects(sale('c'),/buyer that the batch would use/);
});
test('a lagging or busy RPC node delays the sale and does not break it',async()=>{
  const real=server(), seen=new Set(), asked=new Map();
  let ledger=0, delays=0;
  const first=key=>!seen.has(key) && (seen.add(key),delays++,true);
  const slow={
    getLatestLedger:()=>real.getLatestLedger(),
    getAccount:id=>first('account'+id) ? Promise.reject(Error('Account not found: '+id)) : real.getAccount(id),
    async getTransaction(hash){
      if(first('receipt'+hash)) return {status:'NOT_FOUND'};
      const receipt=await real.getTransaction(hash);
      ledger=receipt.ledger ?? ledger;
      return receipt;
    },
    // Answer once from the ledger before, where the last change has not happened yet.
    async simulateTransaction(tx){
      if(ledger && first('ledger'+ledger)) return {error:'HostError: Error(Contract, #5)',latestLedger:ledger-1};
      return real.simulateTransaction(tx);
    },
    sendTransaction(tx){
      const hash=tx.hash().toString(), turn=(asked.get(hash)??0)+1;
      asked.set(hash,turn);
      if(turn===1) return Promise.resolve({status:'TRY_AGAIN_LATER'});
      if(turn===2) return Promise.resolve({status:'ERROR',errorResult:{toJson:()=>({result:'tx_bad_seq'})}});
      return real.sendTransaction(tx);
    },
  };
  const {result}=await sale('a',slow);
  assert.equal(result.out,7760000000n);
  assert.ok(delays>25,`only ${delays} delays were exercised`);
});
