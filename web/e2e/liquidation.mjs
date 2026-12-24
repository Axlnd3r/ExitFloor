// The browser code against tools/localnet, with the published Blend pool Wasm: one side locks
// an order, the other comes later and knows only what is public. Started by scripts/e2e.sh.
import {after, before, test} from 'node:test';
import assert from 'node:assert/strict';
import {execFile, spawn} from 'node:child_process';
import {once} from 'node:events';
import {mkdtemp, readFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {promisify} from 'node:util';
import {Operation, nativeToScVal} from '@stellar/stellar-sdk/base';
import {Check} from '../src/check.mjs';
import {Guard, Liquidation, orderKey} from '../src/liquidation.mjs';
import {network} from '../src/sandbox.mjs';
import {readCodes} from '../codes.mjs';

const {EXITFLOOR_LOCALNET_BIN:binary,EXITFLOOR_WASM_DIR:folder}=process.env;
if(!binary || !folder) throw Error('Run scripts/e2e.sh from the repository root.');
let ledger, local, codes;
before(async()=>{
  codes=await readCodes();
  ledger=spawn(binary,[`${folder}/exitfloor.wasm`,'8018'],{stdio:['ignore','pipe','inherit']});
  const [line]=await once(ledger.stdout,'data');
  local=JSON.parse(line).rpc;
});
after(()=>ledger.kill());

const steps=new Map();
const common=()=>({...network(local),onStep:s=>steps.set(s.name,s)});
const skip=count=>common().skip(count);
const guard=async options=>{
  const box=new Guard({...common(),codes});
  // A file holds everything that the other side gets to know.
  return {box,order:JSON.parse(JSON.stringify(await box.run(options)))};
};
const check=async order=>{
  const {live,sellable,brings,holds,cap,otherCode,approved,desk}=await new Check(common()).read(order.keeper,order.nonce,codes);
  assert.deepEqual(otherCode,[]);
  return {live,sellable,brings,holds,cap,desk,approved:Object.values(approved).join()};
};
const unit=10000000n;
const u32=v=>nativeToScVal(v,{type:'u32'}), u64=v=>nativeToScVal(v,{type:'u64'});
const status=async name=>(await common().rpc.getTransaction(steps.get(name).hash)).status;

test('strangers clear a loan with an order that was locked days before it went bad',async()=>{
  const {box,order}=await guard();
  assert.equal(order.size,800);
  assert.match(steps.get('code').note,/^Uploaded 4 of 5/);           // the ledger starts with Outro only
  // A is lost, and still everything that the pool may hold can be sold.
  const state={live:true,sellable:800n,brings:776n*unit,holds:800n,cap:800n,desk:false,approved:'false,true,true'};
  assert.deepEqual(await check(order),state);
  await skip(3*17280);
  const late=new Liquidation({...common(),order}), result=await late.run();
  // The desk is frozen and A is gone. B takes 400, C the rest.
  assert.equal(result.size,517);
  assert.equal(result.desk,false);
  assert.equal(result.received,400n*9800000n+117n*9600000n);
  assert.equal(result.received,result.repaid+result.gain);
  // The pool gets all of it back: 70% of 700 tUSD and three days of interest.
  assert.ok(result.repaid>490n*unit && result.repaid<491n*unit,String(result.repaid));
  assert.ok(result.surplus>0n && result.surplus<14n*unit,String(result.surplus));
  assert.equal(result.left,283);
  assert.match(steps.get('look').note,/^800 tBILL are locked. The issuer no longer approves buyer A and the desk/);
  // Both refusals are on the ledger, not only in a simulation.
  for(const name of ['over','ordinary']){
    assert.equal(steps.get(name).state,'refused');
    assert.equal(await status(name),'FAILED');
  }
  assert.equal(await status('liquidate'),'SUCCESS');
  // C alone can take what is left. The floor holds because B has paid more than that.
  assert.deepEqual(await check(order),{...state,sellable:283n,brings:283n*9600000n,holds:281n});
  // Not even its operator can withdraw what is left of the order.
  await assert.rejects(box.invoke('operator',order.keeper,'cancel',[u64(order.nonce)]),/code 7/);
  await skip(2*17280);
  assert.deepEqual(await check(order),{...state,live:false,sellable:0n,brings:0n,holds:281n});
  // After the deadline anyone can send the buyers the rest of their cash. B has none left.
  const key=orderKey(order.seller,order.nonce);
  await late.invoke('stranger',order.outro,'expire',[key]);
  for(const [slot,cash] of [[0,594n*unit],[2,4636800000n]])
    assert.equal((await late.invoke('stranger',order.outro,'claim',[key,u32(slot)])).value,cash);
  assert.deepEqual(await late.ask(order.outro,'reserves'),{balance_atoms:0n,owed_atoms:0n});
});

test('a buyer and a borrower who delete their trustlines block nothing',async()=>{
  const {box,order}=await guard({lost:'c'});
  assert.match(steps.get('code').note,/^All five/);
  // Buyer C is approved again. Buyer A closes its trustline, and so does the borrower.
  assert.equal((await check(order)).sellable,800n);
  await box.classic([Operation.setTrustLineFlags({trustor:box.id('c'),asset:box.base,flags:{authorized:true}})],['issuer'],()=>{});
  await box.classic([Operation.changeTrust({asset:box.base,limit:'0'})],['a'],()=>{});
  await box.classic([Operation.payment({destination:box.id('issuer'),asset:box.base,amount:'200'}),
    Operation.changeTrust({asset:box.base,limit:'0'})],['borrower'],()=>{});
  const late=new Liquidation({...common(),order});
  await late.arrive();
  await late.startAuction();
  await late.waitForLot();
  const {received,surplus}=await late.liquidate();
  assert.equal(received,400n*9800000n+117n*9600000n);
  // What belongs to the borrower waits in the keeper until it can be received.
  assert.equal(await late.balance(late.baseId,order.keeper),surplus);
  await box.classic([Operation.changeTrust({asset:box.base})],['borrower'],()=>{});
  await box.classic([Operation.setTrustLineFlags({trustor:order.borrower,asset:box.base,flags:{authorized:true}})],['issuer'],()=>{});
  await late.invoke('stranger',order.keeper,'collect',[late.address(order.borrower)]);
  assert.equal(await late.balance(late.baseId,order.borrower),surplus);
});

// What record.yml does, with a few days between the two parts.
test('the recorder and the check work from the command line',async()=>{
  const at=fileURLToPath(new URL('..',import.meta.url)), box=await mkdtemp(tmpdir()+'/outro-');
  const node=(...args)=>promisify(execFile)(process.execPath,args,{cwd:at,env:{...process.env,EXITFLOOR_LOCALNET:local}});
  const file=`${box}/order.json`, read=async name=>JSON.parse(await readFile(`${box}/${name}.json`,'utf8'));
  await node('record.mjs','lock',file,new Date(Date.now()-60000).toISOString());
  const {order}=await read('order'), look=()=>node('check-order.mjs',order.keeper,String(order.nonce));
  assert.match((await look()).stdout,/Lost: A[^]*frozen[^]*the same Wasm[^]*COVERED. The buyers who are left can take 800 tBILL now, for 776.00/);
  await skip(3*17280);
  await node('record.mjs','liquidate',file,`${box}/done`);
  const {result}=await read('done');
  assert.deepEqual([result.size,result.left,result.desk],[517,283,false]);
  assert.match(await readFile(`${box}/order.md`,'utf8'),/up to 800 tBILL[^]*Refused, as intended/);
  assert.match(await readFile(`${box}/done.md`,'utf8'),/The other two paid 504.32 tUSD for 517 tBILL/);
  assert.match((await look()).stdout,/283 tBILL left to sell[^]*COVERED[^]*so line up a new order/);
  // An order that is not there is an error, never a clean bill of health.
  await assert.rejects(node('check-order.mjs',order.keeper,'2'),/no such order/);
});
