// Three ways out of an asset at this moment, from live mainnet data.
import {BENJI, USDY, YLDS, inspectAsset, parseAmount, parseAsset} from './mainnet.mjs';
import {NEW_YORK, bridgeCost, mayCloseEarly, redemption} from './hours.mjs';
import {card, link} from './run.js';

const form=document.querySelector('#asset-check'), answer=document.querySelector('#asset-answer');
const known={BENJI,YLDS,USDY}, picks=[...form.querySelectorAll('[data-asset]')];
const {code,issuer,amount,wallet}=form.elements;
const mark=()=>picks.forEach(b=>b.setAttribute('aria-pressed',
  String(known[b.dataset.asset].code===code.value.trim() && known[b.dataset.asset].issuer===issuer.value.trim())));
const pick=asset=>{code.value=asset.code;issuer.value=asset.issuer;mark()};
picks.forEach(b=>{b.onclick=()=>{pick(known[b.dataset.asset]);answer.replaceChildren()}});
code.oninput=issuer.oninput=mark;
pick(BENJI);

const count=n=>n.toLocaleString('en-US');
const cash=n=>n.toLocaleString('en-US',{minimumFractionDigits:2,maximumFractionDigits:2});
const clock=date=>new Intl.DateTimeFormat('en-US',{timeZone:NEW_YORK,weekday:'short',hour:'numeric',minute:'2-digit'}).format(date);
const say=(text,problem=false)=>{
  const p=document.createElement('p');
  p.textContent=text;
  p.className=problem?'problem':'verdict';
  answer.append(p);
};
const row=(label,value)=>{
  const node=document.createElement('div'), name=document.createElement('span'), strong=document.createElement('strong');
  node.className='datum';
  name.textContent=label;
  strong.textContent=value;
  node.append(name,strong);
  answer.append(node);
};

function market({asset,name,units}){
  return asset.market===null ?
    card('Open market','No buyer',[`Nobody on the Stellar exchange bids for ${count(units)} ${name}, at any price.`],'lost') :
    card('Open market',`${cash(asset.market)} USDC`,[`${(asset.market/units).toFixed(4)} USDC each, right away.`],'kept');
}
function issuerExit({isBenji,hours}){
  if(!isBenji) return card('Redeem with the issuer','Ask the issuer',['We have measured the hours of BENJI only.'],'lost');
  if(hours.open) return card('Redeem with the issuer','Open now',[
    mayCloseEarly(hours.at) ? 'Usually settles within minutes until 5 PM in New York, but the fund may close early today.' :
      'Until 5 PM in New York, requests usually settle within minutes.',
    'By ACH, the money takes another two to three business days.'],'kept');
  return card('Redeem with the issuer',`Opens ${clock(hours.at)}`,[
    `New York time, ${Math.round(hours.hours)} hours from now. By ACH, the money takes another two to three business days.`],'lost');
}
function exitFloor({asset,name,units,isBenji,hours}){
  if(!asset.gated) return card('Sell through ExitFloor','Not needed',['Anyone can hold this asset, so the open market is simpler.'],'lost');
  const lines=[`${count(asset.approved)} wallets may receive ${name}. Three of them put their cash in first, and you are paid in the same transaction.`];
  if(isBenji && !hours.open)
    lines.push(`A buyer who wants 10% a year for bridging these hours would ask about ${cash(units*bridgeCost(hours.hours))} USD.`);
  const node=card('Sell through ExitFloor','At any hour',lines,'kept');
  node.append('A prototype. ',link('Try it on testnet','#live'));
  node.lastChild.removeAttribute('target');
  return node;
}

form.onsubmit=async event=>{
  event.preventDefault();
  const button=form.querySelector('.primary');
  button.disabled=true;
  answer.replaceChildren();
  try{
    const target=parseAsset(code.value.trim(),issuer.value.trim()), size=parseAmount(amount.value);
    const asset=await inspectAsset(target,size,wallet.value.trim());
    const view={asset,name:target.code,units:Number(size),hours:redemption(),
      isBenji:target.code===BENJI.code && target.issuer===BENJI.issuer};
    const exits=document.createElement('div');
    exits.className='exits';
    exits.append(market(view),issuerExit(view),exitFloor(view));
    answer.replaceChildren(exits);
    row('Issuer must approve each holder',asset.gated?'Yes':'No');
    row('Issuer can withdraw approval',asset.revocable?'Yes':'No');
    row('Trustlines able to receive it',`${count(asset.approved)} of ${count(asset.approved+asset.blocked)}`);
    if(asset.wallet) row('This wallet',asset.wallet[0].toUpperCase()+asset.wallet.slice(1));
  }catch(error){
    answer.replaceChildren();
    say(error instanceof TypeError || error.name==='TimeoutError' ? 'Horizon did not answer. Try again in a minute.' : error.message,true);
  }finally{button.disabled=false}
};
