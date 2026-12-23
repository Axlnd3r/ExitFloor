import exitfloor from 'contract-wasm/exitfloor.wasm';
import keeper from 'contract-wasm/exitfloor_keeper.wasm';
import seller from 'contract-wasm/exitfloor_flash_seller.wasm';
import stage from 'contract-wasm/exitfloor_stage.wasm';
import pool from '../../contracts/keeper/testdata/blend_pool_v2.wasm';
import {Liquidation} from './liquidation.mjs';
import {money} from './quote.mjs';
import {card, explorer, link, network, runView} from './run.js';

// Two decimals are enough on a card. The step list and the ledger keep all seven.
const short=atoms=>money(atoms-atoms%100000n);
const codes={exitfloor,keeper,seller,stage,pool};
runView(document.querySelector('#blend'),{
  work:onStep=>new Liquidation({...network(),codes,onStep}).run(),
  contract:result=>`${result.keeper} (keeper), ${result.pool} (Blend pool)`,
  cards(result){
    const direct=card('The lender, directly','Refused',[
      'It has the cash to repay the debt, but no approval to receive the collateral.'],'lost');
    const done=card('Through ExitFloor',`${short(result.repaid)} tUSD repaid`,[
      `Two buyers paid ${short(result.received)} for ${result.size} tBILL. The liquidator keeps ${short(result.gain)} and put in nothing.`,
      `The borrower gets the other ${short(result.surplus)} tBILL back.`],'kept');
    done.append(link('The transaction',explorer('tx',result.hash)),' · ',link('Blend pool',explorer('contract',result.pool)));
    return [direct,done];
  },
});
