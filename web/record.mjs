// Record Outro on the public testnet, in two parts that may lie days apart.
//
//   node record.mjs lock <order.json> [2026-12-28T04:00Z]    lock an order, optionally announce
//                                                            when the price of tBILL will fall
//   node record.mjs liquidate <order.json> <name>            come along later with new accounts
//
// The second part gets nothing but the file, and the file holds nothing but public facts. No
// key outlives its part. Both send transactions and need owner approval, see AGENTS.md.
import {readFile, writeFile} from 'node:fs/promises';
import {basename} from 'node:path';
import {Guard, Liquidation} from './src/liquidation.mjs';
import {digest, network} from './src/sandbox.mjs';
import {liquidationReport, orderReport} from './src/record.mjs';
import {readCodes} from './codes.mjs';

const [part,file,extra]=process.argv.slice(2);
const usage='Usage: node record.mjs lock <order.json> [time] | liquidate <order.json> <name>';
if(!file || !['lock','liquidate'].includes(part) || (part==='liquidate' && !extra)) throw Error(usage);
const falls=part==='lock' && extra ? Math.floor(Date.parse(extra)/1000) : 0;
if(Number.isNaN(falls)) throw Error(usage);

const began=Date.now(), steps=[];
const onStep=({name,title,state,note,hash,ledger})=>{
  if(state==='running'){if(note) console.log(`  ${note}`);return}
  console.log(`${state.padEnd(8)}${title}${hash?'  '+hash:''}${note?'\n        '+note:''}`);
  steps.push({name,title,state,note,hash,ledger,at:Math.round((Date.now()-began)/1000)});
};
const save=async(path,record,report)=>{
  await writeFile(path+'.json',JSON.stringify(record,null,1)+'\n');
  await writeFile(path+'.md',report(record));
};
const local=process.env.EXITFLOOR_LOCALNET, shared={...network(local),onStep};
const facts={network:local?'Local ledger':'Stellar testnet',started:new Date(began).toISOString()};

if(part==='lock'){
  const codes=await readCodes();
  const order=await new Guard({...shared,codes}).run({falls});
  const wasm=Object.fromEntries(Object.entries(codes).map(([name,code])=>[name,digest(code)]));
  await save(file.replace(/\.json$/,''),{...facts,order,wasm,steps},orderReport);
}else{
  const locked=JSON.parse(await readFile(file,'utf8'));
  const done=await new Liquidation({...shared,order:locked.order}).run();
  const result=Object.fromEntries(Object.entries(done).map(([key,value])=>[key,typeof value==='bigint'?String(value):value]));
  await save(extra,{...facts,result,steps},record=>liquidationReport(locked,record,basename(file,'.json')));
}
