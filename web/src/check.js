import {BENJI, inspectAsset, parseAsset} from './mainnet.mjs';

const form=document.querySelector('#asset-check'), answer=document.querySelector('#asset-answer');
form.elements.code.value=BENJI.code;
form.elements.issuer.value=BENJI.issuer;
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
const count=n=>n.toLocaleString('en-US');
form.onsubmit=async event=>{
  event.preventDefault();
  const button=form.querySelector('button'), {code,issuer,wallet}=form.elements;
  button.disabled=true;
  answer.replaceChildren();
  try{
    const asset=await inspectAsset(parseAsset(code.value.trim(),issuer.value.trim()),wallet.value.trim());
    answer.replaceChildren();
    say(asset.gated && asset.revocable ? 'A buyer can be refused at delivery. This is the case ExitFloor covers.' :
      asset.gated ? 'Buyers need approval first, but the issuer cannot withdraw it later.' :
      'Anyone can hold this asset. A normal exchange or payment is simpler than ExitFloor.');
    row('Issuer must approve each holder',asset.gated?'Yes':'No');
    row('Issuer can withdraw approval',asset.revocable?'Yes':'No');
    row('Issuer can claw tokens back',asset.clawback?'Yes':'No');
    row('Trustlines able to receive it',`${count(asset.approved)} of ${count(asset.approved+asset.blocked)}`);
    if(asset.wallet) row('This wallet',asset.wallet[0].toUpperCase()+asset.wallet.slice(1));
  }catch(error){
    answer.replaceChildren();
    say(error instanceof TypeError || error.name==='TimeoutError' ? 'Horizon did not answer. Try again in a minute.' : error.message,true);
  }finally{button.disabled=false}
};
