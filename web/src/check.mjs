// Can all the collateral in a pool be sold right now? A pool operator asks this before a
// weekend. The keeper's address and the order's number are enough. Everything else is read
// from the ledger, and nothing is signed.
import {Contract, nativeToScVal} from '@stellar/stellar-sdk/base';
import {Market, orderKey} from './liquidation.mjs';
import {sellable, slots} from './quote.mjs';
import {digest} from './sandbox.mjs';

const UNIT=10000000n;
// Blend's exchange rate of a deposit, with twelve decimals.
const RATE=1000000000000n;

export class Check extends Market{
  constructor(options){super({...options,roles:['reader']})}
  // The hash of the Wasm that a contract runs.
  async code(contract){
    const {entries}=await this.rpc.getLedgerEntries(new Contract(contract).getFootprint());
    return entries[0]?.val.toJson().contract_data.val.contract_instance.executable.wasm;
  }
  async read(keeper,nonce,codes){
    const {base,pool,seller,exit_floor:outro}=await this.ask(keeper,'links');
    this.baseId=base;
    const {desk}=await this.ask(seller,'links');
    const [order,run,{config,data},symbol,{closeTime}]=await Promise.all([this.ask(outro,'order',[orderKey(seller,nonce)]),
      this.ask(keeper,'run',[nativeToScVal(nonce,{type:'u64'})]),this.ask(pool,'get_reserve',[this.address(base)]),
      this.ask(base,'symbol'),this.rpc.getLatestLedger()]);
    if(!order) throw Error('This keeper has no such order.');
    const {buyers,expires_at}=order.terms;
    const approved=Object.fromEntries(await Promise.all(slots.map(async slot=>[slot,await this.allowed(buyers[slot])])));
    const same=await Promise.all(Object.entries({keeper,seller,exitfloor:outro,pool})
      .map(async([name,contract])=>[name,await this.code(contract)===digest(codes[name])]));
    // The keeper forgets an order once its size is used up.
    const live=Boolean(run) && order.phase[0]==='Sealed' && BigInt(closeTime)<expires_at;
    const now=live?sellable(order,approved):{size:0n,total:0n};
    return {symbol,live,expires:Number(expires_at),locked:run?.left ?? 0,floor:order.terms.floor_atoms,approved,
      desk:desk?await this.allowed(desk):undefined,otherCode:same.filter(([,equal])=>!equal).map(([name])=>name),
      sellable:now.size,brings:now.total,holds:(data.b_supply*data.b_rate+RATE*UNIT-1n)/RATE/UNIT,cap:config.supply_cap/UNIT};
  }
}
