// Can all the collateral in a Blend pool be sold right now? Reads the ledger, signs nothing.
//
//   node check-order.mjs <keeper contract> <order number>
//
// The exit code is 0 only if every unit in the pool is covered, so a cron job can raise the alarm.
import {Check} from './src/check.mjs';
import {money} from './src/quote.mjs';
import {network} from './src/sandbox.mjs';
import {readCodes} from './codes.mjs';

const [keeper,number]=process.argv.slice(2);
if(!keeper || !/^[1-9]\d*$/.test(number)) throw Error('Usage: node check-order.mjs <keeper contract> <order number>');
const now=await new Check(network(process.env.EXITFLOOR_LOCALNET)).read(keeper,Number(number),await readCodes());
const {symbol,live,approved,sellable,holds,cap}=now;

const names=wanted=>Object.keys(approved).filter(slot=>approved[slot]===wanted).map(slot=>slot.toUpperCase()).join(' and ') || 'none';
const until=new Date(now.expires*1000).toISOString().slice(0,16).replace('T',' ')+' UTC';
const lines={
  Order:live?`${now.locked} ${symbol} left to sell at ${money(now.floor)} or better on average, until ${until}`:`over, it ended ${until} at the latest`,
  Buyers:`approved: ${names(true)}. Lost: ${names(false)}`,
  Desk:now.desk===undefined?'none':now.desk?'approved':'frozen',
  Pool:`holds ${holds} ${symbol} and may take up to ${cap}`,
  Code:now.otherCode.length?`differs from this repository: ${now.otherCode.join(', ')}`:'the same Wasm as in this repository',
};
for(const [name,text] of Object.entries(lines)) console.log(name.padEnd(8)+text);
const covered=holds<=sellable;
console.log(!covered?`\nNOT COVERED. ${holds-sellable} ${symbol} in the pool have no way out through this order.`:
  `\nCOVERED. The buyers who are left can take ${sellable} ${symbol} now, for ${money(now.brings)}.`+
  (cap>sellable?` The pool may still take in more than that, so line up a new order.`:''));
process.exitCode=covered?0:1;
