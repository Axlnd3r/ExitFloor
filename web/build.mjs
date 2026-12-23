import {build} from 'esbuild';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {resolve} from 'node:path';

// EXITFLOOR_LOCALNET points the live sale at tools/localnet for end-to-end tests.
const localnet = process.env.EXITFLOOR_LOCALNET ?? '';
// Contract code that the page can install. scripts/e2e.sh points this at a fresh build.
const wasm = resolve(process.env.EXITFLOOR_WASM_DIR ?? 'wasm');
const dist = localnet ? 'dist-local' : 'dist';
const read = path => readFile(path, 'utf8');
const inputs = ['@fontsource-variable/inter', '@fontsource-variable/space-grotesk',
  '@fontsource/jetbrains-mono', '@motion-canvas/core', 'chroma-js', '@stellar/stellar-sdk',
  '@noble/hashes', '@noble/ed25519', '@exodus/bytes', 'feaxios', '@stellar/varial-sdk',
  '@stellar/js-xdr', 'uint8array-extras', 'bignumber.js'];
const files = {
  '@stellar/varial-sdk': 'NOTICE.md', '@stellar/js-xdr': 'LICENSE.md',
  'uint8array-extras': 'license', 'bignumber.js': 'LICENCE.md',
};
const notices = await Promise.all(inputs.map(async name =>
  name + '\n' + await read(`node_modules/${name}/${files[name] ?? 'LICENSE'}`)));
notices.push('Blend V2 pool contract\n' + await read('../contracts/keeper/testdata/BLEND-LICENSE'));
const result = await build({
  entryPoints: ['src/app.js'], outdir: dist,
  define: {__LOCALNET__: JSON.stringify(localnet)}, write: false, bundle: true,
  format: 'iife', target: 'es2022', loader: {'.woff2': 'dataurl', '.wasm': 'binary', '.csv': 'text'},
  alias: {'contract-wasm': wasm},
  minify: true, legalComments: 'inline', charset: 'utf8',
});
const output = ext => result.outputFiles.find(f => f.path.endsWith(ext)).text;
const page = (await read('src/index.html'))
  .replace('<!-- STYLES -->', () => `<style>${output('.css')}</style>`)
  .replace('<!-- CODE -->', () => `<script>${output('.js')}</script>`)
  .replace('<!-- LICENSES -->', () => `<!--\n${notices.join('\n\n').replaceAll('--', '- -')}\n-->`);
await mkdir(dist, {recursive: true});
await writeFile(`${dist}/index.html`, page);
if (await read(`${dist}/index.html`) !== page) throw Error('Incomplete build output');
console.log(`Built ${dist}/index.html for ${localnet || 'Stellar Testnet'}.`);
