import './style.css';
import './responsive.css';
import './desk.js';
import {bids, floorPrice, holding, maxQuantity, money, quote, route} from './quote.mjs';
import {backdrop, routeDiagram} from './motion.js';

const $ = selector => document.querySelector(selector);
const $$ = selector => [...document.querySelectorAll(selector)];
const qty = $('#qty'), slider = $('#slider'), form = $('#order'), modal = $('dialog');
const columns = $('#buyers');
for (const bid of bids) {
  const row = document.createElement('li');
  row.innerHTML = `<i class="avatar" aria-hidden="true"></i>
    <span>Buyer ${bid.slot}<small>${bid.cap} tBILL</small></span>
    <strong>${money(bid.price)} tUSD</strong>`;
  columns.append(row);
}
$('#escrow').textContent = money(bids.reduce((n,b)=>n+b.price*BigInt(b.cap),0n)) + ' tUSD';

// Only the display of the graph uses pixels and fractional coordinates.
// The price series is the worst average across all single exclusions.
const x = q => 280*q/holding;
const y = q => 10 + (9800000 - Number(quote(q).worst)/q) * 74 / 120000;
const series = Array.from({length:101},(_,i)=>Math.max(1,10*i));
const path = series.map(q=>`${x(q)},${y(q)}`).join(' ');
const lineY = y(maxQuantity);
$('#graph').innerHTML = `<defs>
  <linearGradient id="area" x2="0" y2="1">
    <stop stop-color="#d63d65" stop-opacity=".48"/><stop offset="1" stop-color="#bf113d" stop-opacity=".04"/>
  </linearGradient>
  <pattern id="stripe" width="6" height="6" patternUnits="userSpaceOnUse"><path d="M1 0V6" stroke="#ffd2da33" stroke-width="1"/></pattern>
  </defs>
  <path d="M0 10h280 M0 40h280 M0 92h280 M112 0v92 M224 0v92" stroke="#e5e2f31c" stroke-width="1"/>
  <path d="M0 92 L${path} V92 Z" fill="url(#area)"/>
  <path d="M0 92 L${path} V92 Z" fill="url(#stripe)"/>
  <path d="M0 ${lineY}H280" stroke="#faccd7" stroke-dasharray="4 4" stroke-width="1"/>
  <polyline points="${path}" stroke="#fd86a1" stroke-width="2.4" fill="none"/>
  <g id="selected"><circle r="10" fill="#ff86a142"/><circle r="4" fill="white" stroke="#ff91ac" stroke-width="2"/></g>`;

function validate(){
  const raw = qty.value.trim();
  const q = Number(raw);
  return /^\d+$/.test(raw) && q>0 && q<=holding ? q : null;
}
function refresh(){
  const q = validate();
  const result = q && quote(q);
  const good = result?.safe ?? false;
  if(q) slider.value = String(q);
  const pos = (Number(slider.value)-1)/(holding-1);
  slider.style.setProperty('--percent',`${100*pos}%`);
  qty.setAttribute('aria-invalid',String(!good));
  $('#cash').textContent = result ? money(result.worst) : '–';
  $('#review').disabled = !good;
  $('#check').innerHTML = good ? '<svg aria-hidden="true"><use href="#shield"/></svg>Passes' : result ? 'Below floor' : 'Enter size';
  $('#warning').textContent = good ? '' : result ?
    `Without A, proceeds fall ${money(result.floor-result.worst)} tUSD short. Sell ${maxQuantity} tBILL or fewer.` :
    'Enter a whole number from 1 to 1,000 tBILL.';
  $('#selected').setAttribute('visibility',q?'visible':'hidden');
  if (q) $('#selected').setAttribute('transform',`translate(${x(q)} ${y(q)})`);
}
qty.addEventListener('input',refresh);
slider.addEventListener('input',()=>{qty.value=slider.value;refresh()});
function restore(){qty.value=String(maxQuantity);refresh()}
form.addEventListener('reset',e=>{e.preventDefault();restore()});
$('#limit').addEventListener('click',restore);
refresh();

let size, mask, settled;
function preview(){
  const plan=route(size,mask);
  $('#order-info').textContent = `${size} tBILL at a minimum average of ${money(floorPrice)} tUSD. The seller requires ${money(quote(size).floor)} tUSD.`;
  $('#dialog-title').textContent = settled ? 'Settlement result' : 'Exit simulation';
  $('#scenarios').hidden=settled;
  for(const btn of $$('[data-mask]')) btn.setAttribute('aria-pressed', String(Number(btn.dataset.mask)===mask));
  const excluded=bids.findIndex((_,i)=> !(mask & (1<<i)));
  $('#plan-info').textContent = settled ?
    `Simulated sale complete. The seller keeps ${holding-size} tBILL. Buyers can claim their unused funds separately.` :
    mask===7 ? 'All buyers are eligible. The highest funded bids fill first.' :
    `Buyer ${bids[excluded].slot} is ineligible. The seller must approve this updated route before settlement.`;
  $('#allocations').innerHTML=bids.map((b,i)=>`<tr>
    <td class="${i===excluded?'excluded':''}">${b.slot}${i===excluded?' (out)':''}</td>
    <td>${plan.units[i]}</td><td>${money(plan.refunds[i])}</td></tr>`).join('');
  $('#payout').textContent=money(plan.total)+' tUSD';
  $('#settle').textContent=settled ? 'Back to simulator' : 'Simulate settlement';
}
form.addEventListener('submit',e=>{
  e.preventDefault();
  size=validate();
  if(!size || !quote(size).safe){refresh();qty.focus();return}
  mask=6;settled=false;
  preview();
  modal.showModal();
});
for(const btn of $$('[data-mask]')) btn.addEventListener('click',()=>{mask=Number(btn.dataset.mask);preview()});
$('#close-btn').addEventListener('click',()=>modal.close());
$('#settle').addEventListener('click',()=>{
  if(settled){modal.close();return}
  settled=true;preview();
});
modal.addEventListener('click',e=>{
  const r=modal.getBoundingClientRect();
  if(e.clientX<r.left || e.clientX>r.right || e.clientY<r.top || e.clientY>r.bottom) {
    if(e.target===modal) modal.close();
  }
});

const steps = $$('.steps button');
const notes=[
  'All three buyers fund their bids. A and B could take 600 and 200 tBILL. The seller selects 800 because at 801, losing A would leave a 0.01 tUSD shortfall.',
  'The issuer revokes A’s permission to receive tBILL. The previous plan fails in simulation. No assets move until the seller reviews the new route.',
  'B and C each receive 400 tBILL. B pays 392 tUSD and C pays 384 tUSD. The seller receives 776 tUSD and keeps the remaining 200 tBILL.',
  'A claims 594 tUSD and C claims 192 tUSD. B used the full deposit. These separate refunds bring the remaining escrow balance to zero.'
];
const showRoute=routeDiagram($('#flow'));
$('#story-text').textContent=notes[0];
steps.forEach((step,i)=>step.addEventListener('click',()=>{
  steps.forEach(s=>s.setAttribute('aria-pressed', String(s===step)));
  $('#story-text').textContent=notes[i];
  showRoute(i);
}));

const menu=$('#menu'), nav=$('nav');
function toggle(open){
  nav.classList.toggle('open',open);
  menu.setAttribute('aria-expanded',String(open));
}
menu.addEventListener('click',()=>{
  const opening = !nav.classList.contains('open');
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
function markCurrent(){
  const active=['#testnet','#how','#proof'].includes(location.hash) ? location.hash : '#overview';
  for(const a of $$('nav a')) {
    if(a.hash===active) a.setAttribute('aria-current','location');
    else a.removeAttribute('aria-current');
  }
}
window.addEventListener('hashchange',markCurrent);
markCurrent();
backdrop($('#ribbons'));
