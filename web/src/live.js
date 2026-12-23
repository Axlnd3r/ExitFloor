import exitfloor from 'contract-wasm/exitfloor.wasm';
import {Sandbox} from './sandbox.mjs';
import {holding, money} from './quote.mjs';
import {card, explorer, link, network, runView} from './run.js';

const section=document.querySelector('#live');
const choices=[...section.querySelectorAll('[data-revoke]')];
let revoked='a';
for(const button of choices) button.onclick=()=>{
  revoked=button.dataset.revoke;
  for(const b of choices) b.setAttribute('aria-pressed',String(b===button));
};

runView(section,{
  controls:choices,
  work:onStep=>new Sandbox({...network(),code:exitfloor,onStep}).run(revoked),
  contract:result=>result.contract,
  cards(result,record){
    const failed=record.find(r=>r.state==='refused' && r.hash);
    const plain=card('Plain batch sale','0 tBILL sold',[
      `Buyer ${result.revoked} was no longer approved, so the ledger rejected the whole transaction.`],'lost');
    plain.append(link('Failed transaction',explorer('tx',failed.hash)));
    const floor=card('ExitFloor',`${result.size} tBILL sold`,[
      `${money(result.out)} tUSD at an average of ${money(result.average)}. The floor was ${money(result.floor)}.`,
      `The seller keeps ${result.kept} of ${holding.toLocaleString('en-US')} tBILL to sell later.`],'kept');
    floor.append(link('This run’s contract',explorer('contract',result.contract)));
    return [plain,floor];
  },
});
