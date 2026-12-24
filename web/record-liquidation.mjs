// Run the liquidation once on the public testnet and write down every transaction.
// Usage: node record-liquidation.mjs <name>      (writes <name>.json and <name>.md in about 20 minutes)
// The page replays the JSON file. Needs owner approval, see AGENTS.md.
import {writeFile} from 'node:fs/promises';
import {Liquidation} from './src/liquidation.mjs';
import {digest, server} from './src/sandbox.mjs';
import {report} from './src/record.mjs';
import {readCodes} from './codes.mjs';

const name=process.argv[2];
if(!name) throw Error('Give the path of the record to write, without an ending.');
const codes=await readCodes();
const began=Date.now(), steps=[];
const run=new Liquidation({rpc:server,codes,onStep({name,title,state,note,hash,ledger}){
  if(state==='running'){if(note) console.log(`  ${note}`);return}
  console.log(`${state.padEnd(8)}${title}${hash?'  '+hash:''}${note?'\n        '+note:''}`);
  steps.push({name,title,state,note,hash,ledger,at:Math.round((Date.now()-began)/1000)});
}});
const {hash,ledger,refused,size,revoked,pool,keeper,seller,exitFloor,...amounts}=await run.run();
const record={network:'Stellar testnet',started:new Date(began).toISOString(),
  contracts:{pool,keeper,seller,outro:exitFloor},
  wasm:Object.fromEntries(Object.entries(codes).map(([file,code])=>[file,digest(code)])),
  result:{hash,ledger,refused,size,revoked,...Object.fromEntries(Object.entries(amounts).map(([k,v])=>[k,String(v)]))},
  steps};
await writeFile(name+'.json',JSON.stringify(record,null,1)+'\n');
await writeFile(name+'.md',report(record));
console.log('RECORD '+JSON.stringify(record));
