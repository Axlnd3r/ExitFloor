import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readCodes} from '../codes.mjs';
import {BLEND_POOL, predict} from '../src/liquidation.mjs';
import {digest} from '../src/sandbox.mjs';

// CI compares the other four with a fresh build of this repository.
test('the page ships the pool contract that Blend published',async()=>{
  assert.equal(digest((await readCodes()).pool),BLEND_POOL);
});
test('a contract address is known before the contract exists',()=>{
  // Computed with the Stellar CLI: stellar contract id wasm --salt 07… --source-account G…
  assert.equal(predict('GDAE7WP4RUJ6NKH5QUMPVHUXPCECEEB6OAQ2NFLKHI3E7QS4B4QNV4DR',new Uint8Array(32).fill(7)),
    'CAA6IAOYEVD32KYAG4I2UMDGCTOMBG4HKAXPGYPAGELGXFY4BL4YXUQP');
});
