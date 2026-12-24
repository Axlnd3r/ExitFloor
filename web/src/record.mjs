// What one recorded liquidation shows, for the page and for the written report.
import {NEW_YORK, redemption} from './hours.mjs';
import {money} from './quote.mjs';

export const explorer=(kind,id)=>`https://stellar.expert/explorer/testnet/${kind}/${id}`;
const clock=new Intl.DateTimeFormat('en-US',{timeZone:NEW_YORK,weekday:'long',hour:'numeric',minute:'2-digit'});
const date=new Intl.DateTimeFormat('en-US',{timeZone:NEW_YORK,day:'numeric',month:'long',year:'numeric'});
export const inNewYork=time=>clock.format(time).replace(/ at |, /,' ');
export const dayInNewYork=time=>date.format(time);
export function wait(hours){
  const minutes=Math.round(hours*60), h=Math.floor(minutes/60), m=minutes%60;
  return h?`${h} h${m?` ${m} min`:''}`:`${m} min`;
}
// Two decimals are enough to read. The ledger keeps all seven.
export const short=atoms=>money(BigInt(atoms)-BigInt(atoms)%100000n);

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
| Outro | **Repaid** in ledger ${ledger}: ${tx(hash,'the transaction')}. The operator had no cash and no approval, and buyer ${revoked} had lost its approval on the way |

In that one transaction two buyers paid ${money(BigInt(received))} tUSD for ${size} tBILL and Blend got ${money(BigInt(repaid))} tUSD back. The operator kept ${money(BigInt(gain))} tUSD, and the borrower got ${money(BigInt(surplus))} tBILL back.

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

Steps with several transactions link to the last one. After the run the script read the balances back: the keeper, the flash seller and Outro held nothing, and the keeper had no position left in the pool.
`;
}
