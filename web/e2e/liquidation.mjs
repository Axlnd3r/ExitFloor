// The Blend liquidation from the browser code against tools/localnet, with the published
// Blend pool Wasm. Started by scripts/e2e.sh.
import {after, before, test} from 'node:test';
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {Server} from '@stellar/stellar-sdk/rpc';
import {Liquidation} from '../src/liquidation.mjs';
import {readCodes} from '../codes.mjs';

const {EXITFLOOR_LOCALNET_BIN:binary,EXITFLOOR_WASM_DIR:folder}=process.env;
if(!binary || !folder) throw Error('Run scripts/e2e.sh from the repository root.');
let ledger, network, codes;
before(async()=>{
  codes=await readCodes(folder);
  ledger=spawn(binary,[`${folder}/exitfloor.wasm`,'8018'],{stdio:['ignore','pipe','inherit']});
  const [line]=await once(ledger.stdout,'data');
  network=JSON.parse(line);
});
after(()=>ledger.kill());

const skip=count=>fetch(network.rpc,{method:'POST',
  body:JSON.stringify({jsonrpc:'2.0',id:1,method:'skipLedgers',params:{count}})});
const liquidate=async revoked=>{
  const steps=new Map();
  const box=new Liquidation({rpc:new Server(network.rpc,{allowHttp:true}),friendbot:network.rpc+'/',codes,
    pause:10,tick:left=>skip(Math.min(left,50)),onStep:s=>steps.set(s.name,s)});
  return {result:await box.run(revoked),steps,box};
};
const unit=10000000n;

test('a liquidator without cash or approval clears the loan after a buyer is lost',async()=>{
  const {result,steps,box}=await liquidate('a');
  assert.equal(result.received,776n*unit);
  assert.equal(result.received,result.repaid+result.gain);
  assert.ok(result.repaid>750n*unit && result.repaid<761n*unit,String(result.repaid));
  assert.ok(result.surplus>22n*unit && result.surplus<23n*unit,String(result.surplus));
  assert.match(steps.get('code').note,/^Uploaded 4 of 5/);           // the ledger starts with Outro only
  // The ordinary way fails on the ledger, not only in a simulation.
  const {state,hash}=steps.get('ordinary');
  assert.equal(state,'refused');
  assert.equal((await box.rpc.getTransaction(hash)).status,'FAILED');
});
test('a second run finds the contracts already installed, and buyer B may be the one lost',async()=>{
  const {result,steps}=await liquidate('b');
  assert.equal(result.received,786n*unit);
  assert.match(steps.get('code').note,/^All five/);
});
