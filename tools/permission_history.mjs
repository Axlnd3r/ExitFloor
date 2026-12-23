#!/usr/bin/env node
// Count how often an issuer withdraws approval from holders of a gated asset, from Horizon.
// Usage: node tools/permission_history.mjs [CODE:ISSUER] [days]   (defaults: BENJI, 120)
//
// A withdrawal in the same transaction as an approval for the same wallet is counted apart:
// some issuers approve a wallet, pay it and withdraw the approval in one step.
import {fileURLToPath} from 'node:url';

const HORIZON='https://horizon.stellar.org';
const BENJI='BENJI:GBHNGLLIE3KWGKCHIKMHJ5HVZHYIK7WTBE4QF5PLAKL4CJGSEU7HZIW5';
const HOUR=36e5;

export function permissionChange(op){
  if(op.type==='allow_trust') return op.authorize===true ? 'approve' : op.authorize===false ? 'withdraw' : null;
  if(op.type!=='set_trust_line_flags') return null;
  if(op.set_flags_s?.includes('authorized')) return 'approve';
  return op.clear_flags_s?.includes('authorized') ? 'withdraw' : null;
}
export function summarize(operations,code){
  const changes=operations.filter(op=>op.asset_code===code).map(op=>({op,change:permissionChange(op)}))
    .filter(c=>c.change).sort((a,b)=>Date.parse(a.op.created_at)-Date.parse(b.op.created_at));
  const approvedIn=new Set(changes.filter(c=>c.change==='approve').map(({op})=>op.transaction_hash+op.trustor));
  const approvedAt=new Map(), alone=[], sameTransaction=new Map();
  for(const {op,change} of changes){
    if(change==='approve'){approvedAt.set(op.trustor,Date.parse(op.created_at));continue}
    if(approvedIn.has(op.transaction_hash+op.trustor)){
      sameTransaction.set(op.trustor,(sameTransaction.get(op.trustor)??0)+1);
      continue;
    }
    const since=approvedAt.get(op.trustor);
    alone.push({time:op.created_at,transaction:op.transaction_hash,trustor:op.trustor,
      hoursAfterApproval:since===undefined?null:(Date.parse(op.created_at)-since)/HOUR});
  }
  return {approvals:changes.filter(c=>c.change==='approve').length,alone,
    aloneWallets:new Set(alone.map(a=>a.trustor)).size,
    sameTransaction:[...sameTransaction.values()].reduce((a,b)=>a+b,0),sameTransactionWallets:sameTransaction.size};
}

async function page(url){
  for(let attempt=1;attempt<7;attempt++){
    const reply=await fetch(url).catch(()=>null);
    if(reply?.ok) return reply.json();
    await new Promise(resolve=>setTimeout(resolve,2000*attempt));
  }
  throw Error('Horizon stopped answering. Run again later or shorten the window.');
}
async function main([asset=BENJI,days='120']){
  const [code,issuer]=asset.split(':'), oldest=Date.now()-Number(days)*24*HOUR;
  let url=`${HORIZON}/accounts/${issuer}/operations?order=desc&limit=200&include_failed=false`;
  let scanned=0, first, last;
  const kept=[];
  for(;;){
    const body=await page(url), records=body._embedded.records.filter(op=>Date.parse(op.created_at)>=oldest);
    scanned+=records.length;
    first??=records[0]?.created_at;
    last=records.at(-1)?.created_at ?? last;
    kept.push(...records.filter(permissionChange));
    if(records.length<200) break;
    url=body._links.next.href;
  }
  const s=summarize(kept,code);
  console.log(`${code}: ${scanned} issuer operations from ${last} to ${first}`);
  console.log(`Approvals: ${s.approvals}`);
  console.log(`Withdrawn inside the approving transaction: ${s.sameTransaction} times, ${s.sameTransactionWallets} wallets`);
  console.log(`Withdrawn on its own: ${s.alone.length} times, ${s.aloneWallets} wallets`);
  for(const a of s.alone) console.log(`  ${a.time}  ${a.transaction}  ${a.hoursAfterApproval===null ?
    'approved before the window' : a.hoursAfterApproval.toFixed(1)+' h after approval'}`);
}
if(process.argv[1]===fileURLToPath(import.meta.url)) await main(process.argv.slice(2));
