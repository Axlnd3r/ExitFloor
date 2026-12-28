// What one recorded liquidation shows, for the page and for the written report.
import {NEW_YORK, redemption} from './hours.mjs';
import {money, short} from './quote.mjs';
export {short};

export const explorer=(kind,id)=>`https://stellar.expert/explorer/testnet/${kind}/${id}`;
const clock=new Intl.DateTimeFormat('en-US',{timeZone:NEW_YORK,weekday:'long',hour:'numeric',minute:'2-digit'});
const date=new Intl.DateTimeFormat('en-US',{timeZone:NEW_YORK,weekday:'long',day:'numeric',month:'long',year:'numeric',hour:'numeric',minute:'2-digit'});
export const inNewYork=time=>clock.format(time).replace(/ at |, /,' ');
export const dateInNewYork=time=>date.format(time);
export function wait(hours){
  const minutes=Math.round(hours*60), h=Math.floor(minutes/60), m=minutes%60;
  return h?`${h} h${m?` ${m} min`:''}`:`${m} min`;
}

export function summary(record){
  const step=name=>record.steps.find(s=>s.name===name);
  const at=new Date(Date.parse(record.started)+step('liquidate').at*1000);
  return {...record.result,at,issuer:redemption(at),minutes:Math.round(record.steps.at(-1).at/60)};
}

export function report(record){
  const {hash,ledger,refused,size,revoked,received,repaid,gain,surplus,at,issuer,minutes}=summary(record);
  const tx=(id,text=`\`${id.slice(0,12)}…\``)=>`[${text}](${explorer('tx',id)})`;
  const state={done:'Done',refused:'Refused',failed:'Stopped'};
  return `# One bad loan, three ways out

${record.network}, ${record.started.slice(0,16).replace('T',' ')} UTC, ${minutes} minutes. Written by \`web/record-liquidation.mjs\`, which runs the same code as the site. Every account was created for this run.

A loan of 950 tUSD against 1,070 tBILL goes bad on Blend. tBILL is a test asset that, like BENJI, only moves between wallets its issuer has approved.

| Way out | What happened |
| --- | --- |
| A liquidator with cash but no approval | **Failed** in ledger ${refused.ledger}: ${tx(refused.hash,'the transaction')}. It may not receive the collateral |
| Redeem the collateral with the issuer | ${issuer.open?'Open at that moment. The better way while it lasts':`**Closed.** It was ${inNewYork(at)} in New York. By BENJI's measured hours, a request made then waits ${wait(issuer.hours)}, until ${inNewYork(issuer.at)}`}. Not a testnet step, see [the measurement](benji-redemptions-20261223.md) |
| Outro | **Repaid** in ledger ${ledger}: ${tx(hash,'the transaction')}. The liquidator had no cash and no approval, and buyer ${revoked} had lost its approval on the way |

In that one transaction two buyers paid ${money(BigInt(received))} tUSD for ${size} tBILL and Blend got ${money(BigInt(repaid))} tUSD back. The liquidator kept ${money(BigInt(gain))} tUSD, and the borrower got ${money(BigInt(surplus))} tBILL back.

| Contract | Address |
| --- | --- |
${Object.entries({'Blend V2 pool':'pool',Keeper:'keeper','Flash seller':'seller',Outro:'outro'}).map(([label,key])=>`| ${label} | [\`${record.contracts[key]}\`](${explorer('contract',record.contracts[key])}) |`).join('\n')}

| Wasm | SHA-256 |
| --- | --- |
${Object.entries(record.wasm).map(([name,sum])=>`| ${name} | \`${sum}\` |`).join('\n')}

The pool's Wasm is Blend's own. The price feed and the pool's backstop figures come from \`contracts/stage\`, so that the price can fall from 1.00 to 0.97 on demand.

| Step | Result | Ledger | Transaction |
| --- | --- | ---: | --- |
${record.steps.map(s=>`| ${s.title} | ${state[s.state]}. ${s.note ?? ''} | ${s.hash?s.ledger:''} | ${s.hash?tx(s.hash):s.name==='fund'?'By Friendbot':'Nothing sent'} |`).join('\n')}

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one. After the run the script read the balances back: the keeper, the flash seller and Outro held nothing, and the keeper had no position left in the pool.
`;
}

const instant=new Intl.DateTimeFormat('en-US',{timeZone:'UTC',weekday:'long',day:'numeric',month:'long',hour:'2-digit',minute:'2-digit',hourCycle:'h23'});
export const inUTC=time=>instant.format(time).replace(' at ',', ')+' UTC';
const txLink=(id,text=`\`${id.slice(0,12)}…\``)=>`[${text}](${explorer('tx',id)})`;
const outcomes={done:'Done',refused:'Refused, as intended',failed:'Stopped'};
const stepTable=steps=>`| Step | Result | Ledger | Transaction |
| --- | --- | ---: | --- |
${steps.map(s=>`| ${s.title} | ${outcomes[s.state]}. ${s.note ?? ''} | ${s.hash?s.ledger:''} | ${s.hash?txLink(s.hash):s.name.startsWith('fund')?'By Friendbot':'Nothing sent'} |`).join('\n')}

A step with several transactions shows the ledger of its last one, and its link may lead to an earlier one.`;
const contractNames={pool:'Blend V2 pool',keeper:'Keeper',seller:'Flash seller',outro:'Outro order book',
  desk:'Redemption desk (stand-in)',stage:'Price feed (staged)'};
const lockedAt=record=>new Date(Date.parse(record.started)+record.steps.find(s=>s.name==='arm').at*1000);

export function orderReport(record){
  const {order,wasm,steps}=record;
  return `# An order that waits

${record.network}. Locked on ${inUTC(lockedAt(record))}, open until ${inUTC(order.expires*1000)}. Written by \`web/record.mjs lock\`. Every account was created for this run, and its keys are gone.

Until then anyone can sell up to ${order.size} tBILL through it to clear a bad loan of this pool, and nobody can withdraw it, not even the operator who opened it. Three buyers deposited cash before the pool held any collateral, and the pool may not take more than the ${order.size} tBILL that are proven to have a way out.${order.falls?` The price feed was told in advance to let tBILL fall from 1.00 to 0.97 on ${inUTC(order.falls*1000)}, which makes the loan go bad.`:''}

| Contract | Address |
| --- | --- |
${Object.entries(contractNames).map(([key,label])=>`| ${label} | [\`${order[key]}\`](${explorer('contract',order[key])}) |`).join('\n')}

| Wasm | SHA-256 |
| --- | --- |
${Object.entries(wasm).map(([name,sum])=>`| ${name} | \`${sum}\` |`).join('\n')}

The pool's Wasm is Blend's own. Price feed, backstop figures and desk come from \`contracts/stage\`.

${stepTable(steps)}
`;
}

// `file` is the name of the order's report, which lies next to this one.
export function liquidationReport(locked,record,file='outro-order-testnet'){
  const {order}=locked, {hash,ledger,refused,size,left,received,repaid,gain,surplus,desk}=record.result;
  const at=new Date(Date.parse(record.started)+record.steps.find(s=>s.name==='liquidate').at*1000);
  const issuer=redemption(at), waited=(at-lockedAt(locked))/3600000;
  const amount=value=>money(BigInt(value));
  return `# One bad loan, three ways out

${record.network}, ${inUTC(at)}, ${wait(waited)} after the order was [locked](${file}.md). Written by \`web/record.mjs liquidate\` with accounts that did not exist when the order was made.

| Way out | What happened |
| --- | --- |
| A liquidator with cash but no approval | **Failed** in ledger ${refused.ledger}: ${txLink(refused.hash,'the transaction')}. It may not receive the collateral |
| Redeem the collateral with the issuer | ${issuer.open?'Open at that moment. The better way while it lasts':`**Closed.** It was ${inNewYork(at)} in New York. By BENJI's measured hours, a request made then waits ${wait(issuer.hours)}, until ${inNewYork(issuer.at)}`}. Not a testnet step, see [the measurement](benji-redemptions-20261223.md) |
| Outro | **Repaid** in ledger ${ledger}: ${txLink(hash,'the transaction')}. The caller had no cash, no approval and no part in the order |

${desk?'The desk':'The issuer had frozen the desk and one of the three buyers by then. The other two'} paid ${amount(received)} tUSD for ${size} tBILL. Blend got ${amount(repaid)} tUSD back, the caller kept ${amount(gain)} tUSD, and ${amount(surplus)} tBILL went back to the borrower. ${left} tBILL of the size stay locked for the next loan.

| Contract | Address |
| --- | --- |
${Object.entries(contractNames).map(([key,label])=>`| ${label} | [\`${order[key]}\`](${explorer('contract',order[key])}) |`).join('\n')}

${stepTable(record.steps)} After the run the script read the balances back: the keeper and the flash seller held nothing, the keeper had no position in the pool, and Outro held exactly the deposits that are still open.
`;
}
