// A loan against a gated fund on Blend V2 that goes bad while an Outro order stands guard.
// Two sides that share nothing but public facts:
//
//   Guard        issues the assets, opens a private pool, locks the order and only then lends.
//   Liquidation  comes along later with new accounts of its own and clears the loan.
//
// The pool runs the published Blend Wasm. Its price feed, its backstop figures and the
// redemption desk are staged (contracts/stage).
import {Address, Asset, Account, AuthRequiredFlag, AuthRevocableFlag, Contract, Keypair, Operation, StrKey,
  TransactionBuilder, hash, nativeToScVal, scValToNative, xdr} from '@stellar/stellar-sdk/base';
import {FEE, Sandbox, digest, networkPassphrase} from './sandbox.mjs';
import {bids, floorPrice, money, short, slots} from './quote.mjs';

// Published by the Blend team. The mainnet pool "Fixed V2" runs the same code.
export const BLEND_POOL='a41fc53d6753b6c04eb15b021c55052366a4c8e0e21bc72700f461264ec1350e';
export const LOAN={debt:700, cash:5000, share:70};
// The longest order that the contract accepts, less an hour for a clock that is ahead.
export const WINDOW=5*86400-3600;
// Blend offers 0.5% more of the collateral with every ledger. All of it after 200.
// From then on it forgives a part of the debt with every ledger.
export const RAMP=200;
// The rescue aims at a few ledgers before that point, so that the pool gets all of its money
// back. The direct attempt comes a little earlier still.
const EARLY=5, FIRST=12;
const SECONDS_PER_LEDGER=5;
const UNIT=10000000n;
const ONE=10000000;
const {SUPPLY,SUPPLY_COLLATERAL,WITHDRAW_COLLATERAL,BORROW,REPAY,FILL}=
  {SUPPLY:0,SUPPLY_COLLATERAL:2,WITHDRAW_COLLATERAL:3,BORROW:4,REPAY:5,FILL:6};

const u32=v=>nativeToScVal(v,{type:'u32'});
const u64=v=>nativeToScVal(v,{type:'u64'});
const i128=v=>nativeToScVal(v,{type:'i128'});
const flag=v=>nativeToScVal(v,{type:'bool'});
const text=v=>nativeToScVal(v,{type:'string'});
const id=v=>Address.fromString(v).toScVal();
const list=values=>xdr.ScVal.scvVec(values);
// A contract struct is a map with its field names in order.
const struct=fields=>xdr.ScVal.scvMap(Object.keys(fields).sort().map(key=>
  new xdr.ScMapEntry({key:xdr.ScVal.scvSymbol(key),val:fields[key]})));
const units=n=>BigInt(n)*UNIT;
const whole=n=>Number(n).toLocaleString('en-US');
const request=(type,address,amount)=>struct({address:id(address),amount:i128(amount),request_type:u32(type)});
const reserve=(c_factor,cap)=>struct({c_factor:u32(c_factor),decimals:u32(7),enabled:flag(true),index:u32(0),
  l_factor:u32(ONE),max_util:u32(9500000),r_base:u32(100000),r_one:u32(500000),r_three:u32(15000000),
  r_two:u32(5000000),reactivity:u32(0),supply_cap:i128(units(cap)),util:u32(8000000)});

// The address a contract will have, before it exists.
export function predict(deployer,salt){
  const preimage=xdr.HashIdPreimage.envelopeTypeContractId(new xdr.HashIdPreimageContractId({
    networkId:hash(new TextEncoder().encode(networkPassphrase)),
    contractIdPreimage:xdr.ContractIdPreimage.contractIdPreimageFromAddress(
      new xdr.ContractIdPreimageFromAddress({address:Address.fromString(deployer).toScAddress(),salt})),
  }));
  return StrKey.encodeContract(hash(preimage.toXDR()));
}

export class Market extends Sandbox{
  // `tick` waits while ledgers close. Tests replace it.
  constructor({tick,...options}){
    super(options);
    this.tick=tick ?? (()=>new Promise(resolve=>setTimeout(resolve,SECONDS_PER_LEDGER*1000)));
  }
  build(contract,method,args,source){
    return new TransactionBuilder(source,{fee:FEE,networkPassphrase})
      .addOperation(new Contract(contract).call(method,...args)).setTimeout(120).build();
  }
  async invoke(role,contract,method,args,onHash=()=>{}){
    return this.soroban(this.build(contract,method,args,await this.source(role)),role,onHash);
  }
  async ask(contract,method,args=[]){
    const anyone=new Account(this.id(this.roles[0]),'0');
    return scValToNative((await this.simulated(this.build(contract,method,args,anyone))).result.retval);
  }
  address(who){return id(who)}
  balance(asset,who){return this.ask(asset,'balance',[id(who)])}
  // May this address hold the gated asset? The asset contract cannot answer for an account
  // that has closed its trustline.
  allowed(who){
    return this.ask(this.baseId,'authorized',[id(who)]).catch(error=>{if(error.refused) return false; throw error});
  }
  submission(role,steps,to=this.id(role)){
    const who=id(this.id(role));
    return [who,who,id(to),list(steps.map(step=>request(...step)))];
  }
  // Put a refusal on the ledger. A call that fails cannot be simulated, so simulate one that
  // passes and differs only in its arguments. `amend` corrects the entries it would touch.
  async refuse(role,contract,method,args,passing,onHash,amend=()=>{}){
    const simulation=await this.simulated(this.build(contract,method,passing,new Account(this.id(role),'0')));
    for(const {rootInvocation} of simulation.result.auth) rootInvocation.function.contractFn.args=args;
    amend(simulation.transactionData);
    return this.sendCall(this.build(contract,method,args,await this.source(role)),simulation,role,onHash,'FAILED');
  }
}

export class Guard extends Market{
  // `codes` holds the Wasm of exitfloor, keeper, seller, stage and pool.
  constructor({codes,...options}){
    super({...options,roles:['issuer','cash','lender','borrower','operator',...slots]});
    if(digest(codes.pool)!==BLEND_POOL) throw Error('This is not the published Blend pool.');
    this.codes=codes;
    this.assets(this.id('issuer'),this.id('cash'));
  }
  async create(role,code,constructorArgs,onHash=()=>{},salt=crypto.getRandomValues(new Uint8Array(32))){
    const {hash:sent,value}=await this.deploy(Operation.createCustomContract({
      address:Address.fromString(this.id(role)),wasmHash:hash(code),salt,constructorArgs}),role,onHash);
    return {hash:sent,address:value};
  }
  submit(role,steps,onHash){return this.invoke(role,this.pool,'submit',this.submission(role,steps),onHash)}

  async openMarket(){
    await this.fund('issuer');
    const cash=this.id('cash');
    await this.step('assets','Issue a gated asset',async onHash=>{
      const trust=(role,asset)=>Operation.changeTrust({asset,source:this.id(role)});
      const pay=(role,asset,amount,source)=>
        Operation.payment({destination:this.id(role),asset,amount:String(amount),source});
      const {hash}=await this.classic([
        ...this.roles.slice(1).map(role=>Operation.createAccount({destination:this.id(role),startingBalance:'1000'})),
        Operation.setOptions({setFlags:AuthRequiredFlag|AuthRevocableFlag}),
        Operation.setOptions({setFlags:AuthRevocableFlag,source:cash}),
        ...['lender','borrower',...slots].map(role=>trust(role,this.quote)),
        ...['borrower',...slots].flatMap(role=>[trust(role,this.base),
          Operation.setTrustLineFlags({trustor:this.id(role),asset:this.base,flags:{authorized:true}})]),
        pay('borrower',this.base,1000),
        pay('lender',this.quote,LOAN.cash,cash),
        ...slots.map(role=>pay(role,this.quote,1000,cash)),
      ],['issuer','cash','lender','borrower',...slots],onHash);
      return {hash,note:'Only the borrower and three buyers may hold tBILL.'};
    });
    await this.step('code','Check that the contracts are on the network',async()=>{
      const wanted=[['exitfloor','cash'],['pool','lender'],['keeper','operator'],['seller','borrower'],['stage','a']];
      const sent=await Promise.all(wanted.map(([name,role])=>this.install(this.codes[name],role)));
      const added=sent.filter(Boolean).length;
      return {hash:sent.find(Boolean),note:added?`Uploaded ${added} of 5.`:'All five were there already.'};
    });
    await this.step('pool','Deploy a private Blend V2 pool',async onHash=>{
      this.baseId=this.base.contractId(networkPassphrase);
      this.quoteId=this.quote.contractId(networkPassphrase);
      await Promise.all([[this.base,'issuer'],[this.quote,'cash']].map(([asset,role])=>
        this.deploy(Operation.createStellarAssetContract({asset}),role,()=>{})));
      const pair=[id(this.baseId),id(this.quoteId)], admin=id(this.id('lender'));
      const [floor,stage,desk]=await Promise.all([
        this.create('cash',this.codes.exitfloor,pair),
        this.create('lender',this.codes.stage,[admin,...pair]),
        this.create('operator',this.codes.stage,[admin,...pair])]);
      Object.assign(this,{floor:floor.address,stage:stage.address,desk:desk.address});
      for(const [holder,amount] of [[this.desk,1000],[this.stage,1000000]])
        await this.invoke('cash',this.quoteId,'mint',[id(holder),i128(units(amount))]);
      const pool=await this.create('lender',this.codes.pool,[admin,text('Gated bills'),id(this.stage),
        u32(1000000),u32(4),i128(0n),id(this.stage),id(this.baseId)],onHash);
      this.pool=pool.address;
      return {hash:pool.hash,note:'The same Wasm as Blend’s Fixed V2 pool on mainnet. The price feed is ours, so that the price can fall.'};
    });
    await this.step('keeper','Deploy the keeper and its flash seller',async onHash=>{
      // The two contracts name each other, so one address has to be known in advance.
      const salt=crypto.getRandomValues(new Uint8Array(32));
      this.seller=predict(this.id('borrower'),salt);
      const shared=[id(this.pool),id(this.floor),id(this.baseId),id(this.quoteId)];
      const keeper=await this.create('operator',this.codes.keeper,[id(this.seller),...shared],onHash);
      this.keeper=keeper.address;
      const seller=await this.create('borrower',this.codes.seller,[id(this.keeper),...shared,id(this.desk)],()=>{},salt);
      if(seller.address!==this.seller) throw Error('The flash seller has an unexpected address.');
      return {hash:keeper.hash,note:'They know one redemption desk, which pays 0.999. It is a stand-in.'};
    });
    await this.step('approve','Issuer approves the pool, the desk and the two contracts',async onHash=>{
      let hash;
      for(const contract of [this.pool,this.desk,this.keeper,this.seller])
        ({hash}=await this.invoke('issuer',this.baseId,'set_authorized',[id(contract),flag(true)],onHash));
      return {hash,note:'Once per pool. No liquidator needs an approval of its own.'};
    });
  }

  async lockOrder(window){
    this.expires=Number((await this.rpc.getLatestLedger()).closeTime)+window;
    await this.step('lineup',`Line up buyers at ${money(floorPrice)} tUSD or better`,async onHash=>{
      const terms=struct({buyers:struct(Object.fromEntries(slots.map(s=>[s,id(this.id(s))]))),
        expires_at:u64(this.expires),floor_atoms:i128(floorPrice),requested:u32(1000)});
      const {hash,value}=await this.invoke('operator',this.keeper,'open',[id(this.id('operator')),terms],onHash);
      this.nonce=value;
      this.key=orderKey(this.seller,value);
      return {hash,note:'An Outro order. There is no loan yet, and the pool holds no tBILL.'};
    });
    await this.step('bids','Three approved buyers deposit cash',async onHash=>{
      // One after the other. Each deposit makes the order bigger, and a transaction may only
      // write as much as its own simulation did.
      let hash;
      for(const [i,{cap,price}] of bids.entries())
        ({hash}=await this.invoke(slots[i],this.floor,'fund',[this.key,u32(i),u32(cap),i128(price),u64(this.expires)],onHash));
      return {hash,note:bids.map(b=>`${b.slot} ${b.cap} at ${money(b.price)}`).join(', ')+'.'};
    });
    await this.step('arm','Lock the size that survives losing any one buyer',async onHash=>{
      this.size=(await this.ask(this.floor,'quote',[this.key])).q_max;
      const {hash}=await this.invoke('operator',this.keeper,'arm',[u64(this.nonce),u32(this.size)],onHash);
      return {hash,note:`${this.size} tBILL can be sold at any hour, for any loan of the pool. Nobody can withdraw this before the deadline.`};
    });
  }
  async lend(){
    await this.step('cap',`Let the pool take ${this.size} tBILL and no more`,async onHash=>{
      let hash;
      for(const [asset,factor,cap] of [[this.baseId,9000000,this.size],[this.quoteId,0,100000000]]){
        await this.invoke('lender',this.pool,'queue_set_reserve',[id(asset),reserve(factor,cap)]);
        ({hash}=await this.invoke('lender',this.pool,'set_reserve',[id(asset)],onHash));
      }
      await this.invoke('lender',this.pool,'set_status',[u32(0)]);
      return {hash,note:'The pool’s own supply cap, set to the size that is proven to have a way out.'};
    });
    await this.step('over',`Offer the pool ${this.size+1} tBILL`,async onHash=>{
      const supply=n=>this.submission('borrower',[[SUPPLY_COLLATERAL,this.baseId,units(n)]]);
      const {hash}=await this.refuse('borrower',this.pool,'submit',supply(this.size+1),supply(this.size),onHash);
      return {hash,refused:true,note:'Blend refuses the one unit that could not be sold.'};
    });
    await this.step('loan',`Borrow ${LOAN.debt} tUSD against ${this.size} tBILL`,async onHash=>{
      await this.submit('lender',[[SUPPLY,this.quoteId,units(LOAN.cash)]]);
      const {hash}=await this.submit('borrower',[[SUPPLY_COLLATERAL,this.baseId,units(this.size)],
        [BORROW,this.quoteId,units(LOAN.debt)]],onHash);
      return {hash,note:'A healthy loan at a price of 1.00.'};
    });
  }
  // Two of the four ways out disappear, and the loan goes bad. `falls` is the second from
  // which the price feed shows the lower price. Nobody has to sign when it comes.
  async trouble(lost,falls){
    const name=lost.toUpperCase();
    await this.step('lose',`Issuer withdraws buyer ${name}’s approval`,async onHash=>({
      hash:(await this.classic([Operation.setTrustLineFlags({trustor:this.id(lost),asset:this.base,
        flags:{authorized:false}})],['issuer'],onHash)).hash,
      note:`${name} can no longer receive tBILL.`}));
    await this.step('freeze','Issuer freezes the redemption desk',async onHash=>({
      hash:(await this.invoke('issuer',this.baseId,'set_authorized',[id(this.desk),flag(false)],onHash)).hash,
      note:'A pool that relied on this desk alone would be stuck now.'}));
    await this.step('announce',`The price of tBILL falls to ${money(floorPrice)}`,async onHash=>({
      hash:(await this.invoke('lender',this.stage,'set_price',[id(this.baseId),i128(floorPrice),u64(falls)],onHash)).hash,
      note:falls?`Announced for ${new Date(falls*1000).toISOString().slice(0,16).replace('T',' ')} UTC. The price feed does it on its own.`
        :'The loan is now under Blend’s safety limit.'}));
  }

  // Everything that a stranger needs to know. All of it is on the ledger.
  facts(falls){
    return {issuer:this.id('issuer'),cash:this.id('cash'),pool:this.pool,keeper:this.keeper,seller:this.seller,
      outro:this.floor,desk:this.desk,stage:this.stage,nonce:Number(this.nonce),size:this.size,expires:this.expires,
      falls,borrower:this.id('borrower'),buyers:Object.fromEntries(slots.map(s=>[s,this.id(s)]))};
  }
  async run({lost='a',falls=0,window=WINDOW}={}){
    await this.openMarket();
    await this.lockOrder(window);
    await this.lend();
    await this.trouble(lost,falls);
    return this.facts(falls);
  }
}
export const orderKey=(seller,nonce)=>struct({nonce:u64(nonce),seller:id(seller)});

export class Liquidation extends Market{
  constructor({order,...options}){
    super({...options,roles:['stranger','rival']});
    this.assets(order.issuer,order.cash);
    this.order=order;
    this.key=orderKey(order.seller,order.nonce);
    this.baseId=this.base.contractId(networkPassphrase);
    this.quoteId=this.quote.contractId(networkPassphrase);
  }

  async arrive(){
    await this.fund('stranger');
    await this.step('strangers','Two accounts that had no part in this arrive',async onHash=>{
      const rival=this.id('rival');
      const {hash}=await this.classic([
        Operation.createAccount({destination:rival,startingBalance:'1000'}),
        Operation.changeTrust({asset:this.quote}),
        ...[this.quote,this.base].map(asset=>Operation.changeTrust({asset,source:rival})),
      ],['stranger','rival'],onHash);
      await this.invoke('rival',this.order.stage,'faucet',[id(rival),i128(units(1000))]);
      return {hash,note:'One has 1,000 tUSD, the other has nothing. The issuer has approved neither.'};
    });
    await this.step('look','Look the order up',async()=>{
      const {keeper,nonce,desk,buyers}=this.order;
      const run=await this.ask(keeper,'run',[u64(nonce)]);
      if(!run) throw Error('The order is used up or over.');
      this.left=run.left;
      const lost=[];
      for(const slot of slots) if(!await this.allowed(buyers[slot])) lost.push(`buyer ${slot.toUpperCase()}`);
      if(!await this.allowed(desk)) lost.push('the desk');
      return {note:`${this.left} tBILL are locked. ${lost.length?`The issuer no longer approves ${lost.join(' and ')}.`:'Every way out is open.'}`};
    });
  }
  async startAuction(){
    const {pool,borrower}=this.order, who=id(borrower);
    await this.step('auction','Start Blend’s liquidation auction',async onHash=>{
      const start=()=>this.invoke('stranger',pool,'new_auction',[u32(0),who,
        list([id(this.quoteId)]),list([id(this.baseId)]),u32(LOAN.share)],onHash);
      // Anyone may start it, so somebody else may have been faster.
      const running=async error=>{
        if(!error.refused) throw error;
        return {value:await this.ask(pool,'get_auction',[u32(0),who]).catch(()=>{throw error})};
      };
      const {hash,value}=await start().catch(running);
      this.auction={full:value.block+RAMP,debt:value.bid[this.quoteId],lot:value.lot[this.baseId]};
      this.qty=Math.min(this.left,Number(this.auction.lot*BigInt(RAMP-EARLY)/BigInt(RAMP)/UNIT));
      return {hash,note:`${LOAN.share}% of the loan is for sale, ${short(this.auction.debt)} tUSD of debt. The collateral on offer grows with each ledger.`};
    });
  }
  async reach(ledger,report=()=>{}){
    for(;;){
      const left=ledger-(await this.rpc.getLatestLedger()).sequence;
      if(left<=0) break;
      report(left);
      await this.tick(left);
    }
    this.ledger=Math.max(this.ledger,ledger);
  }
  async waitForLot(){
    const title='Wait until Blend offers enough of the collateral';
    await this.step('wait',title,async()=>{
      let shown;
      await this.reach(this.auction.full-FIRST,left=>{
        const share=Math.min(100,Math.max(0,Math.floor((RAMP-FIRST-left)/2)));
        const note=`${share}% on offer. About ${Math.max(1,Math.round(left*SECONDS_PER_LEDGER/60))} min left.`;
        if(note!==shown) this.onStep({name:'wait',title,state:'running',note:shown=note});
      });
      return {note:`${(RAMP-FIRST)/2}% on offer.`};
    });
  }

  // The usual way.
  async tryDirectly(){
    await this.step('ordinary','The one with cash tries to liquidate directly',async onHash=>{
      const {pool,borrower,buyers}=this.order, rival=this.id('rival');
      const approved=buyers[(await Promise.all(slots.map(async s=>await this.allowed(buyers[s])&&s))).find(Boolean)];
      if(await this.allowed(rival)) throw Error('The approvals are not what this comparison needs.');
      const steps=[[FILL,borrower,100n],[REPAY,this.quoteId,units(1000)],[WITHDRAW_COLLATERAL,this.baseId,units(1000)]];
      const line=who=>xdr.LedgerKey.trustline(new xdr.LedgerKeyTrustLine(
        {accountId:Keypair.fromPublicKey(who).xdrAccountId(),asset:this.base.toTrustLineXDRObject()}));
      const other=line(approved).toXDR('base64');
      const {hash}=await this.refuse('rival',pool,'submit',this.submission('rival',steps),
        this.submission('rival',steps,approved),onHash,data=>{
          const keys=data.getReadWrite();
          if(!keys.some(key=>key.toXDR('base64')===other)) throw Error('The simulated liquidation has an unexpected footprint.');
          data.setReadWrite(keys.map(key=>key.toXDR('base64')===other?line(rival):key));
        });
      this.refused={hash,ledger:this.ledger};
      return {hash,refused:true,note:'It can pay the debt, but it may not receive tBILL. The transaction fails. The same call with an approved receiver passes.'};
    });
  }
  async liquidate(){
    let done;
    await this.step('liquidate','The one without cash liquidates through Outro',async onHash=>{
      const {keeper,nonce,borrower}=this.order;
      await this.reach(this.auction.full-EARLY);
      const {hash,value}=await this.invoke('stranger',keeper,'liquidate',
        [id(this.id('stranger')),u64(nonce),id(borrower),u32(100),u32(this.qty),i128(0n),flag(true)],onHash);
      done={...value,hash,ledger:this.ledger};
      return {hash,note:`${value.desk?'The desk':'The buyers who are left'} paid ${short(value.received)} tUSD for ${whole(this.qty)} tBILL. Blend got ${short(value.repaid)} back.`};
    });
    return done;
  }
  async clear(){
    const {keeper,nonce,borrower}=this.order;
    const before=await this.balance(this.baseId,borrower);
    const done=await this.liquidate();
    await this.checkBooks(done,before);
    return {...done,refused:this.refused,size:this.qty,left:(await this.ask(keeper,'run',[u64(nonce)]))?.left ?? 0};
  }
  // Read everything back from the network rather than trusting the contract's own answer.
  async checkBooks({received,repaid,gain,surplus},before){
    const {keeper,seller,outro,pool,borrower}=this.order;
    const held=await Promise.all([keeper,seller].flatMap(c=>[this.balance(this.baseId,c),this.balance(this.quoteId,c)]));
    const [cash,after,position,reserves]=await Promise.all([this.balance(this.quoteId,this.id('stranger')),
      this.balance(this.baseId,borrower),this.ask(pool,'get_positions',[id(keeper)]),this.ask(outro,'reserves')]);
    const empty=side=>Object.keys(side).length===0;
    if(cash!==gain || after!==before+surplus || received!==repaid+gain || held.some(v=>v!==0n) ||
      reserves.owed_atoms!==reserves.balance_atoms || !empty(position.liabilities) || !empty(position.collateral))
      throw Error('The balances after the liquidation do not add up.');
  }

  async run(){
    await this.arrive();
    await this.startAuction();
    await this.waitForLot();
    await this.tryDirectly();
    return this.clear();
  }
}
