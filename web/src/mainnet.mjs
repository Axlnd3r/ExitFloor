// Read-only questions about real assets, answered by Stellar's public Horizon API.
import {StrKey} from '@stellar/stellar-sdk/base';

export const HORIZON='https://horizon.stellar.org';
export const USDC={code:'USDC',issuer:'GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN'};
export const YLDS={code:'YLDS',issuer:'GAC7MOPTQLQUM3KC24AW4GHS3RLF72LPEZO54AH7EZ6TSMGRB5SOAVH3'};
export const USDY={code:'USDY',issuer:'GAJMPX5NBOG6TQFPQGRABJEEB2YE7RFRLUKJDZAZGAD5GFX4J7TADAZ6'};
export const BENJI={code:'BENJI',issuer:'GBHNGLLIE3KWGKCHIKMHJ5HVZHYIK7WTBE4QF5PLAKL4CJGSEU7HZIW5'};

export function parseAsset(code,issuer){
  if(!/^[A-Za-z0-9]{1,12}$/.test(code)) throw Error('Use an asset code of 1 to 12 letters or digits.');
  if(!StrKey.isValidEd25519PublicKey(issuer)) throw Error('Enter the issuer account, starting with G.');
  return {code,issuer};
}
export function parseAmount(text){
  const value=text.replaceAll(',','').trim();
  if(!/^\d{1,12}(\.\d{1,7})?$/.test(value) || Number(value)===0) throw Error('Enter an amount above zero with at most seven decimals.');
  return value;
}
// The best answer to "send this much, receive USDC", over offers and the built-in pools.
export function bestPath(page){
  const amounts=(page?._embedded.records ?? []).map(r=>Number(r.destination_amount));
  return amounts.length ? Math.max(...amounts) : null;
}
export function describe(record){
  if(!record) throw Error('Mainnet has no asset with this code and issuer.');
  const {flags,accounts}=record;
  return {
    gated:flags.auth_required,revocable:flags.auth_revocable,clawback:flags.auth_clawback_enabled,
    approved:accounts.authorized,
    blocked:accounts.unauthorized+accounts.authorized_to_maintain_liabilities,
  };
}
export function walletStatus(account,{code,issuer}){
  const line=account?.balances?.find(b=>b.asset_code===code && b.asset_issuer===issuer);
  return !line ? 'no trustline' : line.is_authorized ? 'approved' : 'not approved';
}

async function get(path,missing){
  const reply=await fetch(HORIZON+path,{signal:AbortSignal.timeout(15000)});
  if(reply.status===404) return missing;
  if(!reply.ok) throw Error('Horizon did not answer. Try again in a minute.');
  return reply.json();
}
export async function inspectAsset({code,issuer},amount,wallet){
  const [page,paths]=await Promise.all([get(`/assets?asset_code=${code}&asset_issuer=${issuer}`),
    get(`/paths/strict-send?source_asset_type=credit_alphanum${code.length>4?12:4}&source_asset_code=${code}`+
      `&source_asset_issuer=${issuer}&source_amount=${amount}&destination_assets=${USDC.code}%3A${USDC.issuer}`,null)]);
  const asset={...describe(page._embedded.records[0]),market:bestPath(paths)};
  if(wallet){
    if(!StrKey.isValidEd25519PublicKey(wallet)) throw Error('Enter a wallet address starting with G, or leave it empty.');
    asset.wallet=walletStatus(await get('/accounts/'+wallet,null),{code,issuer});
  }
  return asset;
}
