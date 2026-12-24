// A liquidation of gated collateral on Blend V2, start to finish, with accounts that exist
// only for this run. The pool runs the published Blend Wasm. Only its price feed and its
// backstop figures are staged (contracts/stage).
import {Address, Asset, Account, AuthRequiredFlag, AuthRevocableFlag, Contract, Operation, StrKey,
  TransactionBuilder, hash, nativeToScVal, scValToNative, xdr} from '@stellar/stellar-sdk/base';
import {FEE, Sandbox, digest, networkPassphrase} from './sandbox.mjs';
import {bids, floorPrice, maxQuantity, money, short} from './quote.mjs';

// Published by the Blend team. The mainnet pool "Fixed V2" runs the same code.
export const BLEND_POOL='a41fc53d6753b6c04eb15b021c55052366a4c8e0e21bc72700f461264ec1350e';
export const LOAN={collateral:1070, debt:950, cash:5000, share:80};
// Blend offers 0.5% more of the collateral with every ledger. All of it after 200.
export const RAMP=200;
const SECONDS_PER_LEDGER=5;
const slots=['a','b','c'];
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
const request=(type,address,amount)=>struct({address:id(address),amount:i128(amount),request_type:u32(type)});
const reserve=c_factor=>struct({c_factor:u32(c_factor),decimals:u32(7),enabled:flag(true),index:u32(0),
  l_factor:u32(ONE),max_util:u32(9500000),r_base:u32(100000),r_one:u32(500000),r_three:u32(15000000),
  r_two:u32(5000000),reactivity:u32(0),supply_cap:i128(units(100000000)),util:u32(8000000)});

// The address a contract will have, before it exists.
export function predict(deployer,salt){
  const preimage=xdr.HashIdPreimage.envelopeTypeContractId(new xdr.HashIdPreimageContractId({
    networkId:hash(new TextEncoder().encode(networkPassphrase)),
    contractIdPreimage:xdr.ContractIdPreimage.contractIdPreimageFromAddress(
      new xdr.ContractIdPreimageFromAddress({address:Address.fromString(deployer).toScAddress(),salt})),
  }));
  return StrKey.encodeContract(hash(preimage.toXDR()));
}

export class Liquidation extends Sandbox{
  // `codes` holds the Wasm of exitfloor, keeper, seller, stage and pool. `tick` waits while
  // ledgers close. Tests replace it.
  constructor({codes,tick,...options}){
    super({...options,roles:['issuer','cash','lender','borrower','operator',...slots]});
    if(digest(codes.pool)!==BLEND_POOL) throw Error('This is not the published Blend pool.');
    this.codes=codes;
    this.tick=tick ?? (()=>new Promise(resolve=>setTimeout(resolve,SECONDS_PER_LEDGER*1000)));
  }
  async invoke(role,contract,method,args,onHash=()=>{}){
    const raw=new TransactionBuilder(await this.source(role),{fee:FEE,networkPassphrase})
      .addOperation(new Contract(contract).call(method,...args)).setTimeout(120).build();
    return this.soroban(raw,role,onHash);
  }
  async ask(contract,method,args=[],role='issuer'){
    const raw=new TransactionBuilder(new Account(this.id(role),'0'),{fee:FEE,networkPassphrase})
      .addOperation(new Contract(contract).call(method,...args)).setTimeout(120).build();
    return scValToNative((await this.simulated(raw)).result.retval);
  }
  async create(role,code,constructorArgs,onHash=()=>{},salt=crypto.getRandomValues(new Uint8Array(32))){
    const {hash:sent,value}=await this.deploy(Operation.createCustomContract({
      address:Address.fromString(this.id(role)),wasmHash:hash(code),salt,constructorArgs}),role,onHash);
    return {hash:sent,address:value};
  }

  async openMarket(){
    await this.fund();
    const gated=['borrower',...slots], cash=this.id('cash');
    await this.step('assets','Issue a gated asset',async onHash=>{
      const everyone=['cash','lender','borrower','operator',...slots];
      const trust=(role,asset)=>Operation.changeTrust({asset,source:this.id(role)});
      const pay=(role,asset,amount,source)=>
        Operation.payment({destination:this.id(role),asset,amount:String(amount),source});
      const {hash}=await this.classic([
        ...everyone.map(role=>Operation.createAccount({destination:this.id(role),startingBalance:'1000'})),
        Operation.setOptions({setFlags:AuthRequiredFlag|AuthRevocableFlag}),
        ...['lender','borrower','operator',...slots].flatMap(role=>[trust(role,this.base),trust(role,this.quote)]),
        ...gated.map(role=>Operation.setTrustLineFlags({trustor:this.id(role),asset:this.base,flags:{authorized:true}})),
        pay('borrower',this.base,LOAN.collateral),
        pay('lender',this.quote,LOAN.cash+2000,cash),
        ...slots.map(role=>pay(role,this.quote,2000,cash)),
      ],['issuer','cash','lender','borrower','operator',...slots],onHash);
      return {hash,note:'The borrower and three buyers may hold tBILL. The lender and the liquidator may not.'};
    });
    await this.step('code','Check that the contracts are on the network',async()=>{
      const wanted=[['exitfloor','cash'],['pool','lender'],['keeper','operator'],['seller','borrower'],['stage','a']];
      const sent=await Promise.all(wanted.map(([name,role])=>this.install(this.codes[name],role)));
      const added=sent.filter(Boolean).length;
      return {hash:sent[1],note:added?`Uploaded ${added} of 5.`:'All five were there already.'};
    });
    await this.step('pool','Open a private Blend V2 pool',async onHash=>{
      this.baseId=this.base.contractId(networkPassphrase);
      this.quoteId=this.quote.contractId(networkPassphrase);
      await Promise.all([[this.base,'issuer'],[this.quote,'cash']].map(([asset,role])=>
        this.deploy(Operation.createStellarAssetContract({asset}),role,()=>{})));
      const pair=[id(this.baseId),id(this.quoteId)], admin=id(this.id('lender'));
      const [floor,stage]=await Promise.all([
        this.create('cash',this.codes.exitfloor,pair),
        this.create('lender',this.codes.stage,[admin,...pair])]);
      this.floor=floor.address;
      this.stage=stage.address;
      const pool=await this.create('lender',this.codes.pool,[admin,text('Gated bills'),id(this.stage),
        u32(1000000),u32(4),i128(0n),id(this.stage),id(this.baseId)],onHash);
      this.pool=pool.address;
      for(const [asset,factor] of [[this.baseId,9000000],[this.quoteId,0]]){
        await this.invoke('lender',this.pool,'queue_set_reserve',[id(asset),reserve(factor)]);
        await this.invoke('lender',this.pool,'set_reserve',[id(asset)]);
      }
      await this.invoke('lender',this.pool,'set_status',[u32(0)]);
      return {hash:pool.hash,note:'The same Wasm as Blend’s Fixed V2 pool on mainnet. The price feed is ours, so that the price can fall.'};
    });
    await this.step('keeper','Deploy the keeper and its flash seller',async onHash=>{
      // The two contracts name each other, so one address has to be known in advance.
      const salt=crypto.getRandomValues(new Uint8Array(32));
      this.seller=predict(this.id('borrower'),salt);
      const shared=[id(this.pool),id(this.floor),id(this.baseId),id(this.quoteId)];
      const keeper=await this.create('operator',this.codes.keeper,[id(this.seller),...shared],onHash);
      this.keeper=keeper.address;
      const seller=await this.create('borrower',this.codes.seller,[id(this.keeper),...shared],()=>{},salt);
      if(seller.address!==this.seller) throw Error('The flash seller has an unexpected address.');
      return {hash:keeper.hash,note:'Neither holds any tokens between transactions.'};
    });
    await this.step('approve','Issuer approves the pool and the two contracts',async onHash=>{
      let hash;
      for(const contract of [this.pool,this.keeper,this.seller])
        ({hash}=await this.invoke('issuer',this.baseId,'set_authorized',[id(contract),flag(true)],onHash));
      return {hash,note:'Once per pool. No liquidator needs an approval of its own.'};
    });
    await this.step('loan',`Borrow ${LOAN.debt} tUSD against ${LOAN.collateral.toLocaleString('en-US')} tBILL`,async onHash=>{
      await this.submit('lender',[[SUPPLY,this.quoteId,units(LOAN.cash)]]);
      const {hash}=await this.submit('borrower',[[SUPPLY_COLLATERAL,this.baseId,units(LOAN.collateral)],
        [BORROW,this.quoteId,units(LOAN.debt)]],onHash);
      return {hash,note:'A healthy loan at a price of 1.00.'};
    });
  }
  submit(role,steps,onHash){return this.invoke(role,this.pool,'submit',this.submission(role,steps),onHash)}
  submission(role,steps){
    const who=id(this.id(role));
    return [who,who,who,list(steps.map(step=>request(...step)))];
  }

  async startAuction(){
    await this.step('drop','The price of tBILL falls to 0.97',async onHash=>
      ({hash:(await this.invoke('lender',this.stage,'set_price',[id(this.baseId),i128(floorPrice)],onHash)).hash,
        note:'The loan is now under Blend’s safety limit.'}));
    await this.step('auction','Start Blend’s liquidation auction',async onHash=>{
      const {hash,value}=await this.invoke('operator',this.pool,'new_auction',[u32(0),id(this.id('borrower')),
        list([id(this.quoteId)]),list([id(this.baseId)]),u32(LOAN.share)],onHash);
      this.auction={full:value.block+RAMP,debt:Object.values(value.bid)[0],lot:Object.values(value.lot)[0]};
      return {hash,note:`${LOAN.share}% of the loan is for sale. The share of collateral on offer grows with each ledger.`};
    });
  }

  async lineUpBuyers(revoked){
    const now=BigInt((await this.rpc.getLatestLedger()).closeTime), deadline=now+3500n;
    await this.step('open',`Line up buyers at ${money(floorPrice)} tUSD or better`,async onHash=>{
      const terms=struct({buyers:struct(Object.fromEntries(slots.map(s=>[s,id(this.id(s))]))),
        expires_at:u64(deadline),floor_atoms:i128(floorPrice),requested:u32(Number(this.auction.lot/UNIT))});
      const {hash,value}=await this.invoke('operator',this.keeper,'open',[id(this.id('operator')),terms],onHash);
      this.nonce=value;
      this.key=struct({nonce:u64(value),seller:id(this.seller)});
      return {hash,note:'An Outro order. The liquidator has no cash and no approval for tBILL.'};
    });
    await this.step('bids','Three approved buyers deposit cash',async onHash=>{
      // One after the other. Each deposit makes the order bigger, and a transaction may only
      // write as much as its own simulation did.
      let hash;
      for(const [i,{cap,price}] of bids.entries())
        ({hash}=await this.invoke(slots[i],this.floor,'fund',[this.key,u32(i),u32(cap),i128(price),u64(deadline)],onHash));
      return {hash,note:bids.map(b=>`${b.slot} ${b.cap} at ${money(b.price)}`).join(', ')+'.'};
    });
    await this.step('arm',`Lock ${maxQuantity} tBILL before the liquidator owns any`,async onHash=>({
      hash:(await this.invoke('operator',this.keeper,'arm',[u64(this.nonce),u32(maxQuantity)],onHash)).hash,
      note:'A flash loan shows Outro the collateral. The sale now survives losing any one buyer.'}));
    const name=revoked.toUpperCase();
    await this.step('revoke',`Issuer withdraws buyer ${name}’s approval`,async onHash=>({
      hash:(await this.classic([Operation.setTrustLineFlags({trustor:this.id(revoked),asset:this.base,
        flags:{authorized:false}})],['issuer'],onHash)).hash,
      note:`${name} can no longer receive tBILL.`}));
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
    const title='Wait until Blend offers all of the collateral';
    await this.step('wait',title,async()=>{
      let shown;
      await this.reach(this.auction.full,left=>{
        const share=Math.min(100,Math.max(0,Math.floor((RAMP-left)/2)));
        const note=`${share}% on offer. About ${Math.max(1,Math.round(left*SECONDS_PER_LEDGER/60))} min left.`;
        if(note!==shown) this.onStep({name:'wait',title,state:'running',note:shown=note});
      });
      return {note:'All of it is on offer.'};
    });
  }

  // The usual way, at the same moment and on the same terms: all of the collateral is on offer.
  async tryDirectly(revoked){
    await this.step('ordinary','The lender tries first, with its own cash',async onHash=>{
      const approved=slots.find(slot=>slot!==revoked);
      const steps=[[FILL,this.id('borrower'),100n],[REPAY,this.quoteId,units(1000)],
        [WITHDRAW_COLLATERAL,this.baseId,units(LOAN.collateral)]];
      const {hash}=await this.failOnApproval('lender',approved,steps,onHash);
      this.refused={hash,ledger:this.ledger};
      const allowed=who=>this.ask(this.baseId,'authorized',[id(this.id(who))]);
      if(await allowed('lender') || !await allowed(approved)) throw Error('The approvals are not what this comparison needs.');
      return {hash,refused:true,note:'It can pay the 760 tUSD, but the issuer has not approved it to hold tBILL. The transaction fails. The same call with an approved receiver passes.'};
    });
  }
  // Put a refusal on the ledger. A call that fails cannot be simulated, so simulate it with
  // the collateral going to an approved buyer and exchange that one address in the result.
  async failOnApproval(role,approved,steps,onHash){
    const [from,spender,,requests]=this.submission(role,steps);
    const build=async to=>new TransactionBuilder(to===role?await this.source(role):new Account(this.id(role),'0'),
      {fee:FEE,networkPassphrase}).addOperation(new Contract(this.pool)
        .call('submit',from,spender,id(this.id(to)),requests)).setTimeout(120).build();
    const simulation=await this.simulated(await build(approved));
    const line=who=>xdr.LedgerKey.trustline(new xdr.LedgerKeyTrustLine(
      {accountId:this.keys[who].xdrAccountId(),asset:this.base.toTrustLineXDRObject()}));
    const other=line(approved).toXDR('base64'), data=simulation.transactionData;
    const keys=data.getReadWrite();
    if(!keys.some(key=>key.toXDR('base64')===other)) throw Error('The simulated liquidation has an unexpected footprint.');
    data.setReadWrite(keys.map(key=>key.toXDR('base64')===other?line(role):key));
    for(const {rootInvocation} of simulation.result.auth) rootInvocation.function.contractFn.args[2]=from;
    return this.sendCall(await build(role),simulation,role,onHash,'FAILED');
  }

  async settle(revoked){
    let done;
    await this.step('liquidate','Liquidate, sell and repay in one transaction',async onHash=>{
      const borrower=id(this.id('borrower'));
      const {hash,value}=await this.invoke('operator',this.keeper,'liquidate',
        [u64(this.nonce),borrower,u32(100),i128(0n),borrower],onHash);
      done={...value,hash,ledger:this.ledger};
      return {hash,note:`Buyers paid ${short(value.received)} tUSD. Blend got ${short(value.repaid)} back.`};
    });
    const order=await this.ask(this.floor,'order',[this.key]);
    const claims=slots.map((s,i)=>[s,i]).filter(([s])=>order.book[s][1]?.remaining_atoms>0n);
    await this.step('claims','Buyers take back unused cash',async onHash=>{
      const back=[];
      let last;
      for(const [s,i] of claims){
        last=await this.invoke(s,this.floor,'claim',[this.key,u32(i)],onHash);
        back.push(`${s.toUpperCase()} ${money(last.value)}`);
      }
      return {hash:last.hash,note:back.join(', ')+' tUSD.'};
    });
    await this.checkBooks(done);
    return {...done,refused:this.refused,size:maxQuantity,revoked:revoked.toUpperCase(),pool:this.pool,keeper:this.keeper,
      seller:this.seller,exitFloor:this.floor};
  }
  // Read everything back from the network rather than trusting the contract's own answer.
  async checkBooks({received,repaid,gain,surplus}){
    const balance=(asset,who)=>this.ask(asset,'balance',[id(who)]);
    const contracts=[this.keeper,this.seller,this.floor];
    const [cash,...held]=await Promise.all([balance(this.quoteId,this.id('operator')),
      ...contracts.flatMap(c=>[balance(this.baseId,c),balance(this.quoteId,c)])]);
    const kept=await balance(this.baseId,this.id('borrower'));
    const position=await this.ask(this.pool,'get_positions',[id(this.keeper)]);
    const empty=side=>Object.keys(side).length===0;
    if(cash!==gain || kept!==surplus || received!==repaid+gain || held.some(v=>v!==0n) ||
      !empty(position.liabilities) || !empty(position.collateral)) throw Error('The balances after the liquidation do not add up.');
  }

  async run(revoked='a'){
    await this.openMarket();
    await this.startAuction();
    await this.lineUpBuyers(revoked);
    await this.waitForLot();
    await this.tryDirectly(revoked);
    return this.settle(revoked);
  }
}
