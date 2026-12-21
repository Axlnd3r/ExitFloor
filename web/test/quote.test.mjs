import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {quote, route, maxQuantity, money} from '../src/quote.mjs';

const {books} = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url)));
const gold = books.find(book => book.name === 'treasury_example').expect;

test('the seal boundary uses every one-buyer exclusion', () => {
  assert.equal(maxQuantity, gold.q_max);
  for (const item of gold.boundary) {
    const q = quote(item.qty);
    assert.equal(q.safe, item.passes);
    assert.equal(q.worst, BigInt(item.worst_atoms));
    assert.equal(q.floor, BigInt(item.required_atoms));
  }
  assert.equal(money(quote(801).floor - quote(801).worst), '0.01');
});

test('all four settlement plans reproduce the contract fixture', () => {
  for (const plan of gold.settlements) {
    const result = route(800, plan.mask);
    assert.deepEqual(result.units, plan.fills);
    assert.deepEqual(result.refunds, plan.refunds.map(BigInt));
    assert.equal(result.total, BigInt(plan.out_atoms));
  }
});

test('invalid quantities and unsupported masks cannot produce a quote', () => {
  for (const value of [null, 0, 12.4, -10, NaN, 1001, Infinity]) assert.throws(() => quote(value));
  for (const mask of [0, 1, 2, 4, 8]) assert.throws(() => route(800, mask));
});

test('every allowed size reconciles the asset and the pre-funded cash', () => {
  for (let qty = 1; qty <= 1000; qty++) {
    assert.equal(quote(qty).safe, qty <= 800);
    for (const mask of [7,6,5,3]) {
      const r = route(qty, mask);
      assert.equal(r.units.reduce((a,b) => a + b), qty);
      assert.equal(r.refunds.reduce((a,b) => a + b) + r.total, 15620000000n);
      assert.ok(r.refunds.every(v => v >= 0n));
    }
  }
});
