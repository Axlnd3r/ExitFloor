#!/usr/bin/env node
// How long do BENJI holders wait when they redeem? Read from Horizon, no key needed.
// Usage: node tools/redemption_wait.mjs [days] [output.csv]      (default: 120, about 10 minutes)
//
// The issuer writes both ends of a redemption on the ledger. The request carries the memo
// "LIQ|BENJI|<id>". The settlement, in which the holder's BENJI goes back to the issuer,
// carries "NAV 1.00|LIQ|BENJI|<id>".
import {writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {describeRecord, redemption} from '../web/src/hours.mjs';

const ISSUER='GBHNGLLIE3KWGKCHIKMHJ5HVZHYIK7WTBE4QF5PLAKL4CJGSEU7HZIW5';
const HORIZON='https://horizon.stellar.org';
const HOUR=36e5, AT_ONCE=5/60;

export function pair(transactions){
  const requests=new Map(), settlements=new Map();
  for(const {memo='',created_at,hash} of transactions){
    const found=/^(NAV [\d.]+\|)?(LIQ[A-Z]*)\|BENJI\|(\S+)/.exec(memo);
    if(found) (found[1]?settlements:requests).set(found[3],{time:new Date(created_at),hash});
  }
  const done=[], open=[];
  for(const [id,request] of requests){
    const settlement=settlements.get(id);
    if(!settlement){open.push(id);continue}
    const hours=(settlement.time-request.time)/HOUR;
    done.push({requested:request.time,settled:hours>AT_ONCE?settlement.time:null,hours:hours>AT_ONCE?hours:0,
      transactions:[request.hash,settlement.hash]});
  }
  return {done:done.sort((a,b)=>a.requested-b.requested),open};
}

async function page(url){
  for(let attempt=1;attempt<12;attempt++){
    const reply=await fetch(url).catch(()=>null);
    if(reply?.ok) return reply.json();
    await new Promise(resolve=>setTimeout(resolve,4000));
  }
  throw Error('Horizon stopped answering. Run again later or shorten the window.');
}
async function collect(oldest){
  let url=`${HORIZON}/accounts/${ISSUER}/transactions?order=desc&limit=200`, scanned=0;
  const kept=[];
  for(;;){
    const body=await page(url), records=body._embedded.records.filter(tx=>Date.parse(tx.created_at)>=oldest);
    scanned+=records.length;
    kept.push(...records.filter(tx=>tx.memo?.includes('LIQ')).map(({memo,created_at,hash})=>({memo,created_at,hash})));
    if(records.length<200) return {scanned,kept};
    url=body._links.next.href;
  }
}
async function main([days='120',output]){
  const {scanned,kept}=await collect(Date.now()-Number(days)*24*HOUR);
  const {done,open}=pair(kept), s=describeRecord(done);
  console.log(`${scanned} issuer transactions, ${done.length} redemptions with both ends, ${open.length} without`);
  console.log(`Had to wait: ${s.waited} of ${s.total}. Median ${s.median.toFixed(1)} h, longest ${s.longest.toFixed(1)} h, over a day ${s.overDay}`);
  console.log(`Asked on ${s.days} different days. On weekends ${s.weekend}, of which settled at once ${s.weekendAtOnce}`);
  const explained=done.filter(r=>{
    const rule=redemption(r.requested);
    return r.settled ? !rule.open && Math.abs(rule.at-r.settled)<=10*60000 : rule.open;
  }).length;
  console.log(`Explained by the opening hours in web/src/hours.mjs: ${explained} of ${done.length}`);
  for(const r of [...done].sort((a,b)=>b.hours-a.hours).slice(0,4))
    console.log(`  ${r.hours.toFixed(1)} h  ${r.transactions.join('  ')}`);
  const minute=date=>date?date.toISOString().slice(0,16)+'Z':'';
  if(output) await writeFile(output,'requested,settled\n'+done.map(r=>`${minute(r.requested)},${minute(r.settled)}\n`).join(''));
}
if(process.argv[1]===fileURLToPath(import.meta.url)) await main(process.argv.slice(2));
