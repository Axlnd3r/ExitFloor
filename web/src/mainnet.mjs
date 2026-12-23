// Read-only questions about real assets, answered by Stellar's public Horizon API.
import {StrKey} from '@stellar/stellar-sdk/base';

export const HORIZON='https://horizon.stellar.org';
export const BENJI={code:'BENJI',issuer:'GBHNGLLIE3KWGKCHIKMHJ5HVZHYIK7WTBE4QF5PLAKL4CJGSEU7HZIW5'};

export function parseAsset(code,issuer){
  if(!/^[A-Za-z0-9]{1,12}$/.test(code)) throw Error('Use an asset code of 1 to 12 letters or digits.');
  if(!StrKey.isValidEd25519PublicKey(issuer)) throw Error('Enter the issuer account, starting with G.');
  return {code,issuer};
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
export async function inspectAsset({code,issuer},wallet){
  const page=await get(`/assets?asset_code=${code}&asset_issuer=${issuer}`);
  const asset=describe(page._embedded.records[0]);
  if(wallet){
    if(!StrKey.isValidEd25519PublicKey(wallet)) throw Error('Enter a wallet address starting with G, or leave it empty.');
    asset.wallet=walletStatus(await get('/accounts/'+wallet,null),{code,issuer});
  }
  return asset;
}
