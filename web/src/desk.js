import './desk.css';
import * as wallet from '@stellar/varial-sdk';
import {DEMO, ID, actions, atoms, address, qty, key, orderParams, readOrder, slots,
  checkWallet, server, prepare, sign, submit} from './stellar.mjs';
import {money} from './quote.mjs';

const $=s=>document.querySelector(s);
const form=$('#lookup'),fields=form.elements, result=$('#live-result'), panel=$('#live-actions');
const modal=$('#approval'), confirmData=$('#confirm-data');
const modes=[...document.querySelectorAll('[data-mode]')];
let mode='demo', account='', busy=false, current=null, pending=null;
const time=t=>new Date(Number(t)*1000).toISOString().slice(0,19).replace('T',' ')+' UTC';
const short=s=>s.slice(0,7)+'…'+s.slice(-6);
const show=(el,value)=>{el.textContent=value};
function line(node,label,value){
  const row=document.createElement('div');
  const name=document.createElement('span'), content=document.createElement('strong');
  name.textContent=label; content.textContent=value;
  row.className='datum';
  row.append(name,content);
  node.append(row);
}
function status(text,error=false){
  show($('#desk-status'),text);
  $('#desk-status').classList.toggle('problem',error);
}
function clear(){
  current=null;
  result.hidden=true;
  result.replaceChildren();
  panel.replaceChildren();
}
function controls(){
  $('#terms').hidden=mode!=='new';
  $('#terms').disabled=mode!=='new';
  $('#connect').textContent=account?'Disconnect':'Connect wallet';
  $('#account').hidden=!account;
  show($('#account'),account?'Testnet account · '+account:'');
  fields.seller.readOnly=mode!=='find';
  fields.nonce.readOnly=mode==='demo';
  for(const button of modes) button.setAttribute('aria-pressed',String(button.dataset.mode===mode));
  $('#load').textContent=mode==='demo'?'Verify demo order':mode==='new'?'Review new order':'Read order';
  $('#load').disabled=mode==='new' && !account;
}
function changeMode(next){
  mode=next;
  clear();
  controls();
  fields.seller.value=mode==='demo'?DEMO.seller:mode==='new'?account:'';
  fields.nonce.value=mode==='demo'?DEMO.nonce:mode==='new'?String(Date.now()):'';
  status(mode==='demo'?'Read the contract and compare its receipt with the 15 December run.':
    mode==='find'?'Read an order by seller and number. Connect the matching account to act.':
    account?'Choose three buyers and review the order in your wallet. Opening an order moves no tokens.':
    'Connect a testnet wallet to create an order. You can inspect the demo without one.');
}
function message(error){
  if(error instanceof TypeError || /timeout|fetch|network error/i.test(error.message))
    return 'Cannot reach Stellar Testnet. Check the connection and retry. The offline simulator still works.';
  if(/not found|404/i.test(error.message)) return 'Account unavailable. Make sure it is funded on Stellar Testnet.';
  return (error.message || 'Request failed. Check the network and try again.').slice(0,220);
}
async function run(text,operation){
  if(busy) return;
  busy=true;
  const desk=$('.desk');
  desk.inert=true;
  desk.setAttribute('aria-busy','true');
  status(text);
  try{await operation()}
  catch(error){status(message(error),true)}
  finally{busy=false;desk.inert=false;desk.removeAttribute('aria-busy');controls()}
}
for(const b of modes) b.onclick=()=>changeMode(b.dataset.mode);
changeMode('demo');
form.addEventListener('input',()=>{
  clear();
  status('Review the updated details before continuing.');
});

$('#connect').onclick=()=>run('Checking the wallet extension…',async()=>{
  if(account){
    account='';
    if(mode==='new') fields.seller.value='';
    if(current) render(current);
    status('Disconnected locally. Manage site access in your wallet.');
    return;
  }
  if(location.protocol==='file:') throw Error('Use the hosted site or localhost for the wallet. The simulator works in this file.');
  let timeout;
  try{
    const seen=await Promise.race([wallet.isConnected(),new Promise(resolve=>{
      timeout=setTimeout(()=>resolve({isConnected:false}),4000);
    })]);
    if(!seen?.isConnected) throw Error('No extension detected. Enable Varial or Freighter on this site, unlock it and select Testnet.');
  }finally{clearTimeout(timeout)}
  const response=await wallet.requestAccess();
  if(response.error || !response.address) throw Error('Connection declined. You can still verify the demo.');
  const candidate=address(response.address);
  await checkWallet(wallet,candidate);
  account=candidate;
  if(mode==='new') fields.seller.value=account;
  if(current) render(current);
  status('Connected to Stellar Testnet. Read the current order before signing.');
});

const historyURL='https://horizon-testnet.stellar.org/transactions/';
async function historical(){
  const links=[...document.querySelectorAll('#proof-links a')];
  const records=await Promise.all(links.map(async link=>{
    const hash=link.href.split('/').pop();
    const res=await fetch(historyURL+hash,{signal:AbortSignal.timeout(10000)});
    if(!res.ok) throw Error('Historical transaction unavailable.');
    const tx=await res.json();
    if(tx.hash!==hash || !tx.successful) throw Error('Transaction could not be confirmed.');
    return tx;
  }));
  result.hidden=false;
  line(result,'Historical transactions','4 confirmed on Horizon');
  line(result,'Settlement ledger',records[2].ledger);
  line(result,'Recorded example','800 tBILL for 776 tUSD');
  status('The live order could not be read. Only the four linked transaction hashes were verified. Amounts here come from the recorded example.');
}
async function load(id){
  clear();
  let snapshot;
  try{snapshot=await readOrder(id)}
  catch(e){
    if(mode==='demo'){
      try{return await historical()}catch{
        status('Live and historical checks unavailable. See the testnet record for the saved transaction links.',true);
        return;
      }
    }
    throw e;
  }
  if(mode==='demo'){
    const receipt=snapshot.order.receipt[1]?.plan;
    if(snapshot.order.phase[0]!=='Settled' || receipt?.mask!==6 ||
      receipt.out_atoms!==7760000000n || receipt.fills.a!==0 || receipt.fills.b!==400 || receipt.fills.c!==400 ||
      snapshot.order.seal[1]?.qty!==800 || snapshot.order.terms.floor_atoms!==9700000n ||
      !slots.every(s=>snapshot.order.terms.buyers[s]===DEMO.buyers[s]))
      throw Error('The current testnet order differs from the saved evidence. Review the testnet record.');
  }
  current=snapshot;
  render(snapshot);
  status((mode==='demo'?'Receipt matches the demo':'Order read')+' · Testnet ledger '+snapshot.ledger+' · '+time(snapshot.now));
}
form.onsubmit=e=>{
  e.preventDefault();
  const values=Object.fromEntries(new FormData(form));
  if(mode!=='new') return run('Reading the deployed contract…',()=>load(key(values.seller,values.nonce)));
  return run('Checking the order terms…',async()=>{
    if(!account || account!==values.seller) throw Error('Connect the seller account first.');
    const now=BigInt((await server.getLatestLedger()).closeTime);
    await review('open',orderParams(values,now));
  });
};

function render(ctx){
  const {seller,nonce,order,quote,now,plan,warning}=ctx;
  const {terms,phase,book,receipt,seal}=order;
  const past=['Funding','Sealed'].includes(phase[0]) && now>=terms.expires_at;
  result.replaceChildren();
  panel.replaceChildren();
  result.hidden=false;
  line(result,'Order #'+nonce,past?'Deadline passed':phase[0]);
  line(result,'Requested',terms.requested+' tBILL at '+money(terms.floor_atoms)+' tUSD minimum average');
  line(result,'Deadline',time(terms.expires_at));
  if(quote) line(result,'Maximum safe size',quote.q_max+' tBILL');
  if(seal[1]) line(result,'Sealed size',seal[1].qty+' tBILL');
  const fill=receipt[1]?.plan || plan;
  if(fill){
    line(result,'Allocation',slots.map(s=>s.toUpperCase()+' '+fill.fills[s]).join(' · ')+' tBILL');
    line(result,receipt[1]?'Seller received':'Preview payout',money(fill.out_atoms)+' tUSD');
  }
  if(warning) line(result,'Route unavailable',warning);
  const details=document.createElement('details');
  const summary=document.createElement('summary');
  summary.textContent='View buyers, bids and remaining cash';
  details.append(summary);
  for(const s of slots){
    const bid=book[s][1];
    line(details,'Buyer '+s.toUpperCase(),terms.buyers[s]);
    line(details,'Bid',bid?bid.cap+' × '+money(bid.px_atoms)+' tUSD · '+money(bid.remaining_atoms)+' remaining':'Unfunded');
  }
  result.append(details);
  if(mode==='demo') return;
  for(const action of actions(ctx,account)){
    const [method,slot]=action.split(':');
    const p={seller,nonce,terms,plan};
    const group=document.createElement('form');
    const field=(key,label,defaultValue)=>{
      const l=document.createElement('label'),input=document.createElement('input');
      l.textContent=label;
      input.required=true;
      input.name=key;
      input.inputMode='decimal';
      input.value=defaultValue;
      l.append(input); group.append(l);
    };
    if(method==='fund'){
      p.slot=slots.findIndex(k=>terms.buyers[k]===account);
      field('cap','Capacity in tBILL','');
      field('price','Bid in tUSD per unit','');
    }
    if(method==='seal') field('size','Whole tBILL to lock',quote.q_max);
    if(method==='claim') p.slot=Number(slot);
    const button=document.createElement('button');
    button.type='submit';
    button.className=method==='cancel'?'pill':'primary';
    button.textContent={cancel:'Review cancellation',expire:'Review expiry',seal:'Review sale size',
      settle:'Review settlement',fund:'Review deposit',claim:'Review refund for buyer '+'ABC'[p.slot]}[method];
    group.append(button);
    panel.append(group);
    group.onsubmit=e=>{
      e.preventDefault();
      run('Simulating the transaction on testnet…',async()=>{
        const v=Object.fromEntries(new FormData(group));
        if(method==='fund'){p.cap=qty(v.cap);p.price=atoms(v.price)}
        if(method==='seal'){
          p.size=qty(v.size);
          if(p.size>quote.q_max) throw Error('Choose a quantity within the safe limit.');
        }
        await review(method,p);
      });
    };
  }
}

async function review(method,p){
  await checkWallet(wallet,account);
  const {tx,result:output}=await prepare(method,p,account);
  confirmData.replaceChildren();
  const info=(label,v)=>line(confirmData,label,v);
  info('Action',method);
  info('Contract',ID);
  info('Signing account',account);
  info('Seller',p.seller);
  info('Order number',p.nonce);
  info('Deadline',time(p.terms.expires_at));
  info('Terms',p.terms.requested+' tBILL · '+money(p.terms.floor_atoms)+' tUSD average floor');
  if(method==='open') for(const s of slots) info('Buyer '+s.toUpperCase(),p.terms.buyers[s]);
  if(method==='fund'){
    info('Bid',p.cap+' tBILL at '+money(p.price)+' tUSD');
    info('Escrow deposit',money(output)+' tUSD');
  }
  if(method==='claim'){
    info('Refund to',p.terms.buyers[slots[p.slot]]);
    info('Return to buyer',money(output)+' tUSD');
  }
  if(method==='seal'){
    info('Size',p.size+' tBILL');
    info('Minimum proceeds',money(output.floor_total)+' tUSD');
  }
  if(method==='settle'){
    for(const s of slots){
      info('Buyer '+s.toUpperCase()+' · '+p.plan.fills[s]+' tBILL',p.terms.buyers[s]);
    }
    info('Minimum payout',money(p.plan.out_atoms)+' tUSD');
  }
  if(['cancel','expire'].includes(method)) info('Effect','Closes this order. Funded buyers can claim unused deposits.');
  info('Maximum fee',money(BigInt(tx.fee))+' test XLM');
  pending={tx,p,user:account};
  show($('#sign-status'),'');
  status('Simulation passed. Review the transaction before signing.');
  modal.showModal();
  modal.scrollTop=0;
}
$('#decline').onclick=()=>modal.close();
modal.addEventListener('cancel',e=>{if(busy) e.preventDefault()});
modal.onclose=()=>{pending=null};
$('#sign').onclick=async()=>{
  if(!pending||busy) return;
  const {tx,p,user}=pending;
  pending=null;
  $('#sign').disabled=true;
  $('#decline').disabled=true;
  await run('Waiting for your wallet…',async()=>{
    let signed;
    try{
      show($('#sign-status'),'Confirm in the wallet to submit.');
      signed=await sign(wallet,tx,user);
    }finally{modal.close()}
    const hash=[...signed.hash()].map(x=>x.toString(16).padStart(2,'0')).join('');
    const link=$('#tx-link');
    link.hidden=false;
    link.href='https://stellar.expert/explorer/testnet/tx/'+hash;
    show(link,'Last signed transaction · '+short(hash));
    clear();
    status('Submitting to Stellar Testnet…');
    let receipt;
    try{
      receipt=await submit(server,signed,()=>{
        status('Waiting for ledger confirmation…');
      });
    }catch(e){
      throw Error(message(e)+' Check the last signed transaction before retrying.');
    }
    changeMode('find');
    fields.seller.value=p.seller;
    fields.nonce.value=p.nonce.toString();
    const success='Confirmed in ledger '+receipt.ledger+'. ';
    try{
      await load(p);
      status(success+'Order refreshed.');
    }catch{status(success+'Read the order again to refresh its state.')}
  });
  $('#sign').disabled=false;
  $('#decline').disabled=false;
};
