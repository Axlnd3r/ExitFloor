// Read-only verification. Never request a wallet or broadcast the simulated order.
import assert from 'node:assert/strict';
import {DEMO, ID, readOrder, prepare, orderParams, inspect} from './src/stellar.mjs';

const {order,ledger,now}=await readOrder(DEMO);
assert.deepEqual(order.phase,['Settled']);
assert.equal(order.terms.requested,1000);
assert.deepEqual(order.terms.buyers,DEMO.buyers);
assert.equal(order.terms.floor_atoms,9700000n);
assert.equal(order.seal[1].qty,800);
assert.equal(order.seal[1].q_max,800);
assert.deepEqual(order.receipt[1].plan,{mask:6,fills:{a:0,b:400,c:400},out_atoms:7760000000n});
for(const slot of Object.values(order.book)) assert.equal(slot[1].remaining_atoms,0n);
console.log('PASS · Testnet order and receipt match at ledger',ledger,'on',ID);
const reserves=await inspect('reserves');
assert.ok(reserves.balance_atoms>=reserves.owed_atoms);
console.log('PASS · Escrow balance covers reported liabilities');
const terms=orderParams({...DEMO,...DEMO.buyers,nonce:String(now),requested:'1000',floor:'0.97',minutes:'45'},now);
const {tx}=await prepare('open',terms,terms.seller);
assert.equal(tx.signatures.length,0);
console.log('PASS · Simulated open and assembled unsigned testnet transaction. Nothing sent.');
