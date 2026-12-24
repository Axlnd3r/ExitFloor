import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {readCodes} from '../codes.mjs';
import {digest} from '../src/sandbox.mjs';
import {report, short, summary, wait} from '../src/record.mjs';
import {summarize} from '../../tools/permission_history.mjs';

const text=path=>readFile(new URL('../../'+path,import.meta.url),'utf8');
const record=JSON.parse(await text('evidence/liquidation-testnet.json'));

test('the recorded run adds up and used the contracts that the page ships',async()=>{
  const {received,repaid,gain,refused,hash,ledger,issuer}=summary(record);
  assert.equal(record.network,'Stellar testnet');
  assert.equal(BigInt(received),BigInt(repaid)+BigInt(gain));
  assert.ok(ledger>refused.ledger && ledger-refused.ledger<10,'both ways ran within a minute of each other');
  assert.equal(issuer.open,false);
  assert.equal(record.steps.find(s=>s.name==='ordinary').state,'refused');
  for(const id of [hash,refused.hash,...record.steps.flatMap(s=>s.hash ?? [])]) assert.match(id,/^[0-9a-f]{64}$/);
  const shipped=Object.fromEntries(Object.entries(await readCodes()).map(([name,code])=>[name,digest(code)]));
  assert.deepEqual(record.wasm,shipped);
});
test('the written report and the README show the recorded run',async()=>{
  const {hash,refused,repaid,issuer}=summary(record), readme=await text('README.md');
  assert.equal(await text('evidence/liquidation-testnet.md'),report(record));
  for(const part of [hash,refused.hash,short(repaid),wait(issuer.hours)]) assert.ok(readme.includes(part),`README.md should show ${part}`);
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
