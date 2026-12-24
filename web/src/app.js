import './style.css';
import './week.js';
import {startLive, startReplay} from './run.js';
import {mayCloseEarly, redemption} from './hours.mjs';
import {dateInNewYork, explorer, inNewYork, short, summary, wait} from './record.mjs';
import {backdrop} from './motion.js';
import record from '../../evidence/liquidation-testnet.json';

const $=selector=>document.querySelector(selector);
const {at,hash,issuer,refused,repaid}=summary(record);
const fill={
  repaid:short(repaid),
  issuer:issuer.open?'Open':'Closed',
  opens:issuer.open?'Within minutes':`${inNewYork(issuer.at)}, ${wait(issuer.hours)} later`,
  recorded:`Recorded on ${record.network}. ${dateInNewYork(at)} in New York.`,
};
for(const node of document.querySelectorAll('[data-fill]')) node.textContent=fill[node.dataset.fill];
for(const [name,id] of Object.entries({done:hash,refused:refused.hash})) $(`[data-link=${name}]`).href=explorer('tx',id);

$('#replay').onclick=()=>startReplay(record);
$('#watch').onclick=()=>{$('#run').scrollIntoView();startReplay(record)};
$('#live').onclick=()=>startLive();

function tellTime(){
  const now=new Date(), next=redemption(now);
  $('#clock').textContent=`It is ${inNewYork(now)} in New York. `+(!next.open ?
    `A BENJI holder who asks for cash now gets it ${inNewYork(next.at)}, in ${wait(next.hours)}.` :
    mayCloseEarly(now) ? 'BENJI redemptions usually settle within minutes until 5 PM, but the fund may close early today.' :
      'BENJI redemptions settle within minutes until 5 PM. A loan that goes bad tonight has to wait.');
}
tellTime();
setInterval(tellTime,30000);

const menu=$('#menu'), nav=$('nav');
function toggle(open){
  nav.classList.toggle('open',open);
  menu.setAttribute('aria-expanded',String(open));
}
menu.addEventListener('click',()=>{
  const opening=!nav.classList.contains('open');
  toggle(opening);
  if(opening) nav.querySelector('a').focus({preventScroll:true});
});
nav.addEventListener('focusout',e=>{
  if(e.relatedTarget && !nav.contains(e.relatedTarget) && e.relatedTarget!==menu) toggle(false);
});
document.addEventListener('click',e=>{if(!menu.contains(e.target)) toggle(false)});
document.addEventListener('keydown',e=>{
  if(e.key==='Escape' && nav.classList.contains('open')){toggle(false);menu.focus()}
});
nav.addEventListener('click',()=>toggle(false));
backdrop($('#ribbons'));
