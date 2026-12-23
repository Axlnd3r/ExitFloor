import {test} from 'node:test';
import assert from 'node:assert/strict';
import {BENJI, describe, parseAsset, walletStatus} from '../src/mainnet.mjs';
import {summarize} from '../../tools/permission_history.mjs';

// The BENJI record Horizon returned on 23 December 2026, cut to the fields in use.
const benji={accounts:{authorized:1414,authorized_to_maintain_liabilities:0,unauthorized:1197},
  flags:{auth_required:true,auth_revocable:true,auth_immutable:false,auth_clawback_enabled:true}};

test('a gated asset is described by its flags and approval counts',()=>{
  assert.deepEqual(describe(benji),{gated:true,revocable:true,clawback:true,approved:1414,blocked:1197});
  assert.throws(()=>describe(undefined),/no asset/);
});
test('asset and wallet lookups reject malformed input and match on both code and issuer',()=>{
  assert.deepEqual(parseAsset(BENJI.code,BENJI.issuer),BENJI);
  for(const code of ['','TOOLONGCODE12','A/B','A&x=1']) assert.throws(()=>parseAsset(code,BENJI.issuer));
  assert.throws(()=>parseAsset('BENJI','GABC'));
  const line={asset_code:'BENJI',asset_issuer:BENJI.issuer,is_authorized:true};
  assert.equal(walletStatus({balances:[line]},BENJI),'approved');
  assert.equal(walletStatus({balances:[{...line,is_authorized:false}]},BENJI),'not approved');
  assert.equal(walletStatus({balances:[{...line,asset_issuer:'GOTHER'}]},BENJI),'no trustline');
  assert.equal(walletStatus(null,BENJI),'no trustline');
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
