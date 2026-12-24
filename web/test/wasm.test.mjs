import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readCodes} from '../codes.mjs';
import {BLEND_POOL, predict} from '../src/liquidation.mjs';
import {digest} from '../src/sandbox.mjs';

// The contract that has been on testnet since 15 December.
const PUBLISHED='3f754d4bcbfad697c4b39ab7aa12aad4cb07210a62de60500b2087e9210e30d2';

test('the page ships the published Outro and Blend code',async()=>{
  const codes=await readCodes();
  assert.equal(digest(codes.pool),BLEND_POOL);
  assert.equal(digest(codes.exitfloor),PUBLISHED);
});
test('a contract address is known before the contract exists',()=>{
  // Computed with the Stellar CLI: stellar contract id wasm --salt 07… --source-account G…
  assert.equal(predict('GDAE7WP4RUJ6NKH5QUMPVHUXPCECEEB6OAQ2NFLKHI3E7QS4B4QNV4DR',new Uint8Array(32).fill(7)),
    'CAA6IAOYEVD32KYAG4I2UMDGCTOMBG4HKAXPGYPAGELGXFY4BL4YXUQP');
});
