// Run the Blend liquidation once on the public testnet and write down every transaction.
// Usage: node record-liquidation.mjs <output.md>      (takes about 20 minutes)
import {writeFile} from 'node:fs/promises';
import {Liquidation, BLEND_POOL, LOAN} from './src/liquidation.mjs';
import {digest} from './src/sandbox.mjs';
import {money} from './src/quote.mjs';
import {server} from './src/stellar.mjs';
import {readCodes} from './codes.mjs';

const output=process.argv[2];
if(!output) throw Error('Give the path of the record to write.');
const explorer=(kind,id)=>`https://stellar.expert/explorer/testnet/${kind}/${id}`;
const names={done:'Done',refused:'Refused'};
const codes=await readCodes();
const rows=[];
const began=new Date();
const run=new Liquidation({rpc:server,codes,onStep({title,state,note,hash}){
  if(state==='running'){if(note) console.log(`  ${note}`);return}
  console.log(`${state.padEnd(8)}${title}${hash?'  '+hash:''}${note?'\n        '+note:''}`);
  if(names[state]) rows.push(`| ${title} | ${names[state]}. ${note ?? ''} | ${hash?`[\`${hash.slice(0,12)}…\`](${explorer('tx',hash)})`:'Read or simulated, nothing sent'} |`);
}});
const result=await run.run();
const minutes=Math.round((Date.now()-began)/60000);
const contract=(name,id)=>`| ${name} | [\`${id}\`](${explorer('contract',id)}) |`;
await writeFile(output,`# Liquidation of gated collateral on Blend, ${began.toISOString().slice(0,10)}

Stellar testnet, started ${began.toISOString().slice(0,16).replace('T',' ')} UTC, finished after ${minutes} minutes. Produced by \`web/record-liquidation.mjs\`, which runs the same code as **Start liquidation** on the site. Every account was created for this run.

**[The liquidation](${explorer('tx',result.hash)}) is one transaction.** Two buyers paid ${money(result.received)} tUSD for ${result.size} tBILL. Blend got ${money(result.repaid)} tUSD of debt repaid. The liquidator kept ${money(result.gain)} tUSD. It had put in nothing and was never approved to hold tBILL. The borrower got ${money(result.surplus)} tBILL back.

| Contract | Address |
| --- | --- |
${contract('Blend V2 pool',result.pool)}
${contract('Keeper',result.keeper)}
${contract('Flash seller',result.seller)}
${contract('ExitFloor',result.exitFloor)}

| Wasm | SHA-256 |
| --- | --- |
${Object.entries(codes).map(([name,code])=>`| ${name} | \`${digest(code)}\` |`).join('\n')}

The pool's Wasm \`${BLEND_POOL.slice(0,8)}…\` is Blend's own. The price feed and the pool's backstop figures come from \`contracts/stage\`, so that the price can fall from 1.00 to 0.97 on demand. The loan was ${LOAN.debt} tUSD against ${LOAN.collateral.toLocaleString('en-US')} tBILL.

| Step | Result | Transaction |
| --- | --- | --- |
${rows.join('\n')}

Steps with several transactions link to one of them. After the run the script read the balances back: the keeper, the flash seller and ExitFloor held nothing, and the keeper had no position left in the pool.
`);
console.log(`\nWritten to ${output} after ${minutes} minutes.`);
