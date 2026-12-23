import './live.css';
import {Server} from '@stellar/stellar-sdk/rpc';
import {FRIENDBOT, Sandbox, WASM_HASH} from './sandbox.mjs';
import {holding, money} from './quote.mjs';
import {server} from './stellar.mjs';

/* global __LOCALNET__ */
const local=__LOCALNET__;
const $=s=>document.querySelector(s);
const start=$('#run-start'), list=$('#run-steps'), note=$('#run-status'), outcome=$('#run-result');
const choices=[...document.querySelectorAll('[data-revoke]')];
const explorer=(kind,id)=>`https://stellar.expert/explorer/testnet/${kind}/${id}`;
const labels={running:'Working',done:'Done',refused:'Refused',failed:'Stopped'};
let revoked='a', record=[];

const element=(tag,text,className)=>{
  const node=document.createElement(tag);
  if(text!==undefined) node.textContent=text;
  if(className) node.className=className;
  return node;
};
const link=(text,href)=>{
  const a=element('a',text);
  Object.assign(a,{href,target:'_blank',rel:'noopener'});
  return a;
};
for(const button of choices) button.onclick=()=>{
  revoked=button.dataset.revoke;
  for(const b of choices) b.setAttribute('aria-pressed',String(b===button));
};

function show({name,title,state,note:text,hash}){
  let item=list.querySelector(`[data-step="${name}"]`);
  if(!item){
    item=element('li');
    item.dataset.step=name;
    item.append(element('span','','mark'),element('div'),element('span','','trail'));
    list.append(item);
  }
  const known=hash ?? item.dataset.hash;
  if(known) item.dataset.hash=known;
  item.dataset.state=state;
  item.querySelector('.mark').title=labels[state];
  item.children[1].replaceChildren(element('strong',title),...(text?[element('p',text)]:[]));
  item.lastElementChild.replaceChildren(...(known?[link(known.slice(0,8)+'…',explorer('tx',known))]:[]));
  if(state==='running') note.textContent=title+'…';
  else record.push({title,state,text,hash:known});
}

function finish(result){
  const card=(heading,figure,lines,className)=>{
    const node=element('div',undefined,'outcome '+className);
    node.append(element('span',heading),element('strong',figure),...lines.map(line=>element('p',line)));
    return node;
  };
  const failed=record.find(r=>r.state==='refused' && r.hash);
  const plain=card('Plain batch sale','0 tBILL sold',[
    `Buyer ${result.revoked} was no longer approved, so the ledger rejected the whole transaction.`],'lost');
  plain.append(link('Failed transaction',explorer('tx',failed.hash)));
  const floor=card('ExitFloor',`${result.size} tBILL sold`,[
    `${money(result.out)} tUSD at an average of ${money(result.average)}. The floor was ${money(result.floor)}.`,
    `The seller keeps ${result.kept} of ${holding.toLocaleString('en-US')} tBILL to sell later.`],'kept');
  floor.append(link('This run’s contract',explorer('contract',result.contract)));
  const copy=element('button','Copy transaction list','pill');
  copy.type='button';
  copy.onclick=async()=>{
    const rows=record.map(r=>`| ${r.title} | ${labels[r.state]} | ${r.hash?`[\`${r.hash.slice(0,12)}…\`](${explorer('tx',r.hash)})`:'Checked without a transaction'} |`);
    const text=[`Contract: ${result.contract}`,`Finished: ${new Date().toISOString()}`,'','| Step | Result | Transaction |','| --- | --- | --- |',...rows].join('\n');
    try{await navigator.clipboard.writeText(text);copy.textContent='Copied'}
    catch{copy.textContent='Copying is blocked in this browser'}
  };
  outcome.replaceChildren(plain,floor,copy);
  outcome.hidden=false;
}

async function options(){
  if(!local) return {rpc:server,friendbot:FRIENDBOT,wasmHash:WASM_HASH};
  const {wasmHash}=await (await fetch(local)).json();
  return {rpc:new Server(local,{allowHttp:true}),friendbot:local+'/',wasmHash,pause:50};
}
start.onclick=async()=>{
  start.disabled=true;
  choices.forEach(b=>{b.disabled=true});
  record=[];
  list.replaceChildren();
  outcome.hidden=true;
  note.classList.remove('problem');
  const began=performance.now();
  try{
    const result=await new Sandbox({...await options(),onStep:show}).run(revoked);
    const seconds=Math.round((performance.now()-began)/1000);
    finish(result);
    const sent=record.filter(r=>r.hash).length;
    note.textContent=`Finished in ${seconds} seconds with ${sent} linked transactions. The escrow is empty and every key is gone when you close this tab.`;
  }catch(error){
    note.classList.add('problem');
    const offline=error instanceof TypeError || /timeout|network/i.test(error.message);
    note.textContent=(offline?'Stellar Testnet did not answer.':error.message)+' Start again to use fresh accounts.';
  }finally{
    start.disabled=false;
    choices.forEach(b=>{b.disabled=false});
    start.firstChild.textContent='Run it again ';
  }
};
