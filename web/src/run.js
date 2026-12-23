// The list of steps that both live runs share. Each step links to its transaction.
import './run.css';
import {Server} from '@stellar/stellar-sdk/rpc';
import {FRIENDBOT} from './sandbox.mjs';
import {server} from './stellar.mjs';

/* global __LOCALNET__ */
const local=__LOCALNET__;
const labels={running:'Working',done:'Done',refused:'Refused',failed:'Stopped'};
export const explorer=(kind,id)=>`https://stellar.expert/explorer/testnet/${kind}/${id}`;

export function element(tag,text,className){
  const node=document.createElement(tag);
  if(text!==undefined) node.textContent=text;
  if(className) node.className=className;
  return node;
}
export function link(text,href){
  const a=element('a',text);
  Object.assign(a,{href,target:'_blank',rel:'noopener'});
  return a;
}
export function card(heading,figure,lines,className){
  const node=element('div',undefined,'outcome '+className);
  node.append(element('span',heading),element('strong',figure),...lines.map(line=>element('p',line)));
  return node;
}

// The public testnet, or tools/localnet when the page was built for it.
export function network(){
  if(!local) return {rpc:server,friendbot:FRIENDBOT};
  const skip=count=>fetch(local,{method:'POST',
    body:JSON.stringify({jsonrpc:'2.0',id:1,method:'skipLedgers',params:{count}})});
  return {rpc:new Server(local,{allowHttp:true}),friendbot:local+'/',pause:50,
    tick:async left=>{await skip(Math.min(left,20));await new Promise(resolve=>setTimeout(resolve,400))}};
}

// `work` runs with a step callback. `cards` turns its result into nodes, given all steps.
export function runView(section,{controls=[],work,cards,contract}){
  const [start,list,note,outcome]=['.run-start','.run-steps','.run-status','.run-result'].map(s=>section.querySelector(s));
  let record=[];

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
  function copyButton(result){
    const copy=element('button','Copy transaction list','pill');
    copy.type='button';
    copy.onclick=async()=>{
      const rows=record.map(r=>`| ${r.title} | ${labels[r.state]} | ${r.hash?`[\`${r.hash.slice(0,12)}…\`](${explorer('tx',r.hash)})`:'Checked without a transaction'} |`);
      const text=[`Contract: ${contract(result)}`,`Finished: ${new Date().toISOString()}`,'','| Step | Result | Transaction |','| --- | --- | --- |',...rows].join('\n');
      try{await navigator.clipboard.writeText(text);copy.textContent='Copied'}
      catch{copy.textContent='Copying is blocked in this browser'}
    };
    return copy;
  }

  start.onclick=async()=>{
    start.disabled=true;
    controls.forEach(b=>{b.disabled=true});
    record=[];
    list.replaceChildren();
    outcome.hidden=true;
    note.classList.remove('problem');
    const began=performance.now();
    try{
      const result=await work(show);
      const seconds=Math.round((performance.now()-began)/1000);
      outcome.replaceChildren(...cards(result,record),copyButton(result));
      outcome.hidden=false;
      const time=seconds<150?`${seconds} seconds`:`${Math.round(seconds/60)} minutes`;
      note.textContent=`Finished in ${time} with ${record.filter(r=>r.hash).length} linked transactions. The escrow is empty and every key is gone when you close this tab.`;
    }catch(error){
      note.classList.add('problem');
      const offline=error instanceof TypeError || /timeout|network/i.test(error.message);
      note.textContent=(offline?'Stellar Testnet did not answer.':error.message)+' Start again to use fresh accounts.';
    }finally{
      start.disabled=false;
      controls.forEach(b=>{b.disabled=false});
      start.firstChild.textContent='Run it again ';
    }
  };
}
