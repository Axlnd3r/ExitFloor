// The list of steps. It replays the recorded run, or shows a new one as it happens.
import {Server} from '@stellar/stellar-sdk/rpc';
import exitfloor from 'contract-wasm/exitfloor.wasm';
import keeper from 'contract-wasm/exitfloor_keeper.wasm';
import seller from 'contract-wasm/exitfloor_flash_seller.wasm';
import stage from 'contract-wasm/exitfloor_stage.wasm';
import pool from '../../contracts/keeper/testdata/blend_pool_v2.wasm';
import {FRIENDBOT, server} from './sandbox.mjs';
import {Liquidation} from './liquidation.mjs';
import {explorer, short} from './record.mjs';

/* global __LOCALNET__ */
const local=__LOCALNET__;
const $=selector=>document.querySelector(selector);
const list=$('#run-steps'), status=$('#run-status'), outcome=$('#run-result');
const buttons=[$('#replay'),$('#live'),$('#watch')];
const labels={running:'Working',done:'Done',refused:'Failed, as expected',failed:'Stopped'};
// The step that opens each part of the story.
const parts={fund:'The loan',drop:'It goes bad',open:'Buyers line up',wait:'Two ways to liquidate it'};
const calm=matchMedia('(prefers-reduced-motion: reduce)');
status.textContent='The recording takes about a minute. A live run takes about 20 minutes, because Blend offers the collateral bit by bit over 200 ledgers.';

function element(tag,text,className){
  const node=document.createElement(tag);
  if(text!==undefined) node.textContent=text;
  if(className) node.className=className;
  return node;
}
function link(text,href){
  const a=element('a',text);
  Object.assign(a,{href,target:'_blank',rel:'noopener'});
  return a;
}
const minutes=seconds=>`${Math.floor(seconds/60)}:${String(seconds%60).padStart(2,'0')}`;

function show({name,title,state,note,hash,at}){
  let item=list.querySelector(`[data-step="${name}"]`);
  let follow=false;
  if(!item){
    // Keep the newest step in view, unless the visitor has scrolled away from the list.
    const last=(list.lastElementChild ?? list).getBoundingClientRect();
    follow=last.bottom>0 && last.top<innerHeight;
    if(parts[name]) list.append(element('li',parts[name],'part'));
    item=element('li');
    item.dataset.step=name;
    item.append(element('span','','mark'),element('div'),element('span','','trail'));
    list.append(item);
  }
  if(hash) item.dataset.hash=hash;
  item.dataset.state=state;
  item.querySelector('.mark').title=labels[state];
  item.children[1].replaceChildren(element('strong',title),...(note?[element('p',note)]:[]));
  const known=item.dataset.hash;
  item.lastElementChild.replaceChildren(...(known?[link(known.slice(0,8)+'…',explorer('tx',known))]:[]),
    ...(at===undefined?[]:[element('small',minutes(at))]));
  if(follow && item.getBoundingClientRect().bottom>innerHeight-90)
    item.scrollIntoView({block:'center',behavior:calm.matches?'auto':'smooth'});
}
function finish({hash,refused,ledger,repaid,received,gain,surplus,size}){
  const line=(...parts)=>{const p=element('p');p.append(...parts);return p};
  outcome.replaceChildren(
    line(link(`Ledger ${refused.ledger.toLocaleString('en-US')}`,explorer('tx',refused.hash)),
      ': the lender had the cash, but not the approval. Its transaction failed.'),
    line(link(`Ledger ${ledger.toLocaleString('en-US')}`,explorer('tx',hash)),
      `: Outro sold ${size} tBILL for ${short(received)} tUSD and repaid ${short(repaid)} to the pool. The liquidator started with nothing and kept ${short(gain)}. The borrower got ${short(surplus)} tBILL back.`));
  outcome.hidden=false;
  const {top,bottom}=outcome.getBoundingClientRect();
  if(top<innerHeight+200 && bottom>innerHeight) outcome.scrollIntoView({block:'end',behavior:calm.matches?'auto':'smooth'});
}
function begin(){
  buttons.forEach(b=>{b.disabled=true});
  list.replaceChildren();
  outcome.hidden=true;
  status.classList.remove('problem');
}
const release=()=>buttons.forEach(b=>{b.disabled=false});

export async function startReplay(record){
  begin();
  const pause=ms=>new Promise(resolve=>setTimeout(resolve,calm.matches?0:ms));
  const total=record.steps.at(-1).at;
  for(const [i,step] of record.steps.entries()){
    status.textContent=`Recording from ${record.network}, ${Math.round(total/60)} minutes shortened to one.`;
    show({name:step.name,title:step.title,state:'running'});
    if(step.name==='wait') for(let share=0;share<=100;share+=4){
      show({name:step.name,title:step.title,state:'running',note:`${share}% on offer.`});
      await pause(260);
    }
    // Time to read, longer for the two transactions that matter.
    await pause(['ordinary','liquidate'].includes(step.name)?2600:1100);
    show(step);
    await pause(['ordinary','liquidate'].includes(step.name)?3400:i?1300:500);
  }
  finish(record.result);
  status.textContent=`End of the recording. The run took ${Math.round(total/60)} minutes.`;
  release();
}

// The public testnet, or tools/localnet when the page was built for it.
function network(){
  if(!local) return {rpc:server,friendbot:FRIENDBOT};
  const skip=count=>fetch(local,{method:'POST',signal:AbortSignal.timeout(5000),
    body:JSON.stringify({jsonrpc:'2.0',id:1,method:'skipLedgers',params:{count}})}).catch(()=>{});
  return {rpc:new Server(local,{allowHttp:true,timeout:5000}),friendbot:local+'/',pause:50,
    tick:async left=>{await skip(Math.min(left,20));await new Promise(resolve=>setTimeout(resolve,400))}};
}
export async function startLive(){
  begin();
  const began=performance.now(), seconds=()=>Math.round((performance.now()-began)/1000);
  try{
    const codes={exitfloor,keeper,seller,stage,pool};
    const result=await new Liquidation({...network(),codes,onStep:step=>{
      if(step.state==='running') status.textContent=`${step.title}… Keep this tab open.`;
      show(step.state==='running'?step:{...step,at:seconds()});
    }}).run();
    finish(result);
    status.textContent=`Finished in ${minutes(seconds())} minutes. The contracts hold nothing, and every key is gone when you close this tab.`;
  }catch(error){
    status.classList.add('problem');
    const offline=error instanceof TypeError || /timeout|network/i.test(error.message);
    status.textContent=(offline?'Stellar testnet did not answer.':error.message)+' Start again to use fresh accounts.';
  }finally{release()}
}
