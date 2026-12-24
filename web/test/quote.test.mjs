import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {bids, floorPrice, money, sellable, short, slots} from '../src/quote.mjs';

const {books} = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url)));
const mask = bits => Object.fromEntries(slots.map((slot, i) => [slot, Boolean(bits & (1 << i))]));
// The way the contract returns an order. `sold` is what each buyer has bought so far.
const order = (book, qty, sold = [0, 0, 0]) => ({
  terms: {floor_atoms: BigInt(book.floor_atoms)},
  seal: ['Present', {qty}],
  book: Object.fromEntries(book.bids.map(({cap, px_atoms}, i) => [slots[i], ['Funded',
    {cap, px_atoms: BigInt(px_atoms), remaining_atoms: BigInt(cap - sold[i]) * BigInt(px_atoms)}]])),
});
const gold = books.find(book => book.name === 'treasury_example');

test('the example book of the site is the golden one', () => {
  assert.deepEqual(bids.map(({slot, cap, price}) => [slot, cap, String(price)]),
    gold.bids.map(({slot, cap, px_atoms}) => [slot, cap, px_atoms]));
  assert.equal(String(floorPrice), gold.floor_atoms);
});

test('a locked order can be sold in full in every golden case', () => {
  let cases = 0;
  for (const book of books) {
    for (const {qty, mask: bits, out_atoms} of book.expect.settlements) {
      if (qty > book.expect.q_max) continue;
      assert.deepEqual(sellable(order(book, qty), mask(bits)), {size: BigInt(qty), total: BigInt(out_atoms)});
      cases++;
    }
  }
  assert.ok(cases >= 8, String(cases));
});

test('what is left counts, and so does what earlier sales brought above the floor', () => {
  // C alone pays less than the floor, so it can only use up what the others paid above it.
  assert.equal(sellable(order(gold, 800), mask(4)).size, 0n);
  assert.equal(sellable(order(gold, 800, [600, 0, 0]), mask(4)).size, 200n);
  assert.equal(sellable(order(gold, 800, [10, 0, 0]), mask(4)).size, 20n);
  // A alone pays more, but only has the cash for 600.
  assert.equal(sellable(order(gold, 800), mask(1)).size, 600n);
  assert.equal(sellable(order(gold, 800), mask(0)).size, 0n);
  assert.equal(sellable(order(gold, 800, [600, 200, 0]), mask(7)).size, 0n);
});

test('amounts are written exactly or cut to two decimals', () => {
  assert.equal(money(9864005019n), '986.4005019');
  assert.equal(short(9864005019n), '986.40');
  assert.equal(money(12345678900000n), '1,234,567.89');
});
