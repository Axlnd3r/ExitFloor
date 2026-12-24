// The Wasm files for Node. The page gets the same files from build.mjs. scripts/e2e.sh points
// both at a fresh build.
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';

export const files={
  exitfloor:'exitfloor.wasm',
  keeper:'exitfloor_keeper.wasm',
  seller:'exitfloor_flash_seller.wasm',
  stage:'exitfloor_stage.wasm',
};
export const blendPool=fileURLToPath(new URL('../contracts/keeper/testdata/blend_pool_v2.wasm',import.meta.url));

const folder=process.env.EXITFLOOR_WASM_DIR ?? fileURLToPath(new URL('wasm',import.meta.url));

export async function readCodes(){
  const paths=[...Object.entries(files).map(([name,file])=>[name,`${folder}/${file}`]),['pool',blendPool]];
  return Object.fromEntries(await Promise.all(paths.map(async([name,path])=>[name,new Uint8Array(await readFile(path))])));
}
