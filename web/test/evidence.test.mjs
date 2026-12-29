import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {readCodes} from '../codes.mjs';
import {BLEND_POOL} from '../src/liquidation.mjs';
import {liquidationReport, orderReport, report, short, summary, wait} from '../src/record.mjs';
import {digest} from '../src/sandbox.mjs';
import {redemption} from '../src/hours.mjs';
import {summarize} from '../../tools/permission_history.mjs';

const text=path=>readFile(new URL('../../'+path,import.meta.url),'utf8');
const record=JSON.parse(await text('evidence/liquidation-testnet.json'));

// The contracts of commit f2fb0d1, one day older than the ones that the page ships now.
const EARLIER={
  exitfloor:'3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2',
  keeper:'67e1fa8bb4e33d047b8fa4bf57e58b5ec849d5a751f763fa386d6d3c24537d12',
  seller:'318ee7fe4f7a8c010f219457dc7129330d5040a70f1f39253c33a03ba49233ef',
  stage:'39202f2a31a0a9b685ce62127c6ec035c1d985e8c2739a053b719c24835e8225',
  pool:BLEND_POOL,
};

test('the recorded run adds up',async()=>{
  const {received,repaid,gain,refused,hash,ledger,issuer}=summary(record);
  assert.equal(record.network,'Stellar testnet');
  assert.equal(BigInt(received),BigInt(repaid)+BigInt(gain));
  assert.ok(ledger>refused.ledger && ledger-refused.ledger<10,'both ways ran within a minute of each other');
  assert.equal(issuer.open,false);
  assert.equal(record.steps.find(s=>s.name==='ordinary').state,'refused');
  for(const id of [hash,refused.hash,...record.steps.flatMap(s=>s.hash ?? [])]) assert.match(id,/^[0-9a-f]{64}$/);
  assert.deepEqual(record.wasm,EARLIER);
});
test('the written report and the README show the recorded run',async()=>{
  const {hash,refused,repaid,issuer}=summary(record), readme=await text('README.md');
  assert.equal(await text('evidence/liquidation-testnet.md'),report(record));
  for(const part of [hash,refused.hash,short(repaid),wait(issuer.hours)]) assert.ok(readme.includes(part),`README.md should show ${part}`);
});
for(const name of ['outro-order-testnet','outro-order-2-testnet']) test(`${name} runs the contracts of this repository and is reported as recorded`,async()=>{
  const locked=JSON.parse(await text(`evidence/${name}.json`)), {order,steps,wasm}=locked;
  const shipped=Object.fromEntries(Object.entries(await readCodes()).map(([name,code])=>[name,digest(code)]));
  assert.deepEqual(wasm,shipped);
  assert.equal(await text(`evidence/${name}.md`),orderReport(locked));
  // First the way out, then the loan. Only one step was meant to be refused.
  const at=name=>steps.findIndex(step=>step.name===name);
  assert.ok(at('arm')<at('cap') && at('cap')<at('loan') && at('loan')<at('lose'));
  assert.deepEqual(steps.filter(s=>s.state!=='done').map(s=>[s.name,s.state]),[['over','refused']]);
  // BENJI is closed when the price falls, and the order is still open.
  assert.equal(redemption(new Date(order.falls*1000)).open,false);
  assert.ok(order.falls<order.expires);
  assert.ok((await text('README.md')).includes(steps[at('arm')].hash),'README.md should link to the locked order');
});
test('strangers used that order days later, and the README says so',async()=>{
  const read=async name=>JSON.parse(await text(`evidence/${name}.json`));
  const locked=await read('outro-order-testnet'), used=await read('outro-liquidation-testnet'), readme=await text('README.md');
  const {hash,ledger,refused,received,repaid,gain,size,left,desk}=used.result;
  assert.equal(await text('evidence/outro-liquidation-testnet.md'),liquidationReport(locked,used));
  assert.ok(liquidationReport(locked,used,'another-order').includes('[locked](another-order.md)'),'a report links to the order it used');
  assert.equal(BigInt(received),BigInt(repaid)+BigInt(gain));
  assert.deepEqual([size+left,desk],[locked.order.size,false]);
  assert.ok(ledger>refused.ledger && ledger-refused.ledger<10,'both ways ran within a minute of each other');
  assert.ok(Date.parse(used.started)-Date.parse(locked.started)>90*3600000,'more than 90 hours apart');
  for(const part of [hash,refused.hash,short(repaid),`${left} tBILL`]) assert.ok(readme.includes(part),`README.md should show ${part}`);
});
test('strangers used the second order while the fund was closed, and the README says so',async()=>{
  const read=async name=>JSON.parse(await text(`evidence/${name}.json`));
  const locked=await read('outro-order-2-testnet'), used=await read('outro-liquidation-2-testnet'), readme=await text('README.md');
  const {hash,ledger,refused,received,repaid,gain,size,left,desk}=used.result;
  assert.equal(await text('evidence/outro-liquidation-2-testnet.md'),liquidationReport(locked,used,'outro-order-2-testnet'));
  assert.equal(BigInt(received),BigInt(repaid)+BigInt(gain));
  assert.deepEqual([size+left,desk],[locked.order.size,false]);
  assert.ok(ledger>refused.ledger && ledger-refused.ledger<10,'both ways ran within a minute of each other');
  // The loan was bad and BENJI was closed from the first step to the last.
  const began=Date.parse(used.started), at=new Date(began+used.steps.find(s=>s.name==='liquidate').at*1000);
  assert.ok(began>locked.order.falls*1000,'the price had fallen');
  for(const time of [new Date(began),at]) assert.equal(redemption(time).open,false);
  for(const part of [hash,refused.hash,short(repaid),wait(redemption(at).hours)]) assert.ok(readme.includes(part),`README.md should show ${part}`);
});
test('withdrawals inside the approving transaction are counted apart',()=>{
  const at=h=>new Date(Date.UTC(2026,9,1,h)).toISOString();
  const op=(h,tx,trustor,authorize,extra)=>({type:'allow_trust',asset_code:'BENJI',created_at:at(h),transaction_hash:tx,trustor,authorize,...extra});
  const flags=(h,tx,trustor,set,clear)=>({type:'set_trust_line_flags',asset_code:'BENJI',created_at:at(h),transaction_hash:tx,trustor,set_flags_s:set,clear_flags_s:clear});
  const s=summarize([
    op(1,'t1','X',true),op(5,'t2','X',false),            // lost four hours later
    op(2,'t3','Y',true),op(2,'t3','Y',false),            // approved for one transaction
    flags(3,'t4','Z',undefined,['authorized']),          // approved before the window
    flags(4,'t5','Z',['authorized']),
    flags(6,'t6','Z',undefined,['clawback_enabled']),    // not an approval change
    op(7,'t7','W',false,{asset_code:'OTHER'}),
  ],'BENJI');
  assert.equal(s.approvals,3);
  assert.deepEqual([s.alone.length,s.aloneWallets,s.sameTransaction,s.sameTransactionWallets],[2,2,1,1]);
  assert.deepEqual(s.alone.map(a=>a.hoursAfterApproval),[null,4]);
});
