import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {bridgeCost, describeRecord, fundHoliday, mayCloseEarly, parseRecord, redemption} from '../src/hours.mjs';
import {pair} from '../../tools/redemption_wait.mjs';

const record=parseRecord(await readFile(new URL('../../evidence/benji-redemptions-20261223.csv',import.meta.url),'utf8'));
const at=text=>new Date(text);

test('the published figures follow from the recorded redemptions',()=>{
  const s=describeRecord(record);
  assert.deepEqual([s.total,s.waited,s.overDay,s.weekend,s.weekendAtOnce,s.days],[359,102,30,33,0,106]);
  assert.equal(s.median.toFixed(1),'13.9');
  assert.equal(s.longest.toFixed(1),'92.2');
});
test('the page and the README quote the recorded figures',async()=>{
  const {total,waited,median,longest}=describeRecord(record);
  for(const file of ['../src/index.html','../../README.md']){
    const text=await readFile(new URL(file,import.meta.url),'utf8');
    for(const figure of [`${waited} of ${total}`,`${median.toFixed(1)} hours`,`${Math.round(longest)} hours`])
      assert.ok(text.includes(figure),`${file} should say ${figure}`);
  }
});
test('the opening hours explain the recorded redemptions',()=>{
  const wrong=record.filter(({requested,settled})=>{
    const rule=redemption(requested);
    return settled ? rule.open || Math.abs(rule.at-settled)>10*60000 : !rule.open;
  });
  // Nine requests from the Columbus Day weekend settled six hours late, and two others were slow.
  assert.equal(wrong.length,11);
  assert.ok(wrong.every(r=>r.settled),'every request that settled at once was made in opening hours');
});
test('nights, weekends, bank holidays and daylight saving move the next settlement',()=>{
  assert.equal(redemption(at('2026-12-23T15:00Z')).open,true);
  assert.equal(redemption(at('2026-12-23T22:30Z')).at.toISOString(),'2026-12-24T12:31:00.000Z');
  assert.equal(redemption(at('2026-12-24T23:00Z')).at.toISOString(),'2026-12-28T12:31:00.000Z');  // Christmas on a Friday
  assert.equal(redemption(at('2026-12-25T15:00Z')).at.toISOString(),'2026-12-28T12:31:00.000Z');
  assert.equal(redemption(at('2026-07-10T22:00Z')).at.toISOString(),'2026-07-13T11:31:00.000Z');  // summer time
});
test('the fund is closed when either the exchange or the Federal Reserve is',()=>{
  const day=text=>new Date(text+'T00:00Z');
  for(const d of ['2026-01-19','2026-04-03','2026-05-25','2026-07-03','2026-09-07','2026-10-12','2026-11-11','2026-11-26',
    '2026-12-25','2027-01-01','2027-03-26','2027-07-05','2027-12-24']) assert.equal(fundHoliday(day(d)),true,d);
  for(const d of ['2026-01-12','2026-04-10','2026-05-18','2026-11-19','2026-11-27','2026-12-24','2021-12-31'])
    assert.equal(fundHoliday(day(d)),false,d);
  assert.equal(mayCloseEarly(at('2026-12-24T15:00Z')),true);
  assert.equal(mayCloseEarly(at('2026-12-23T15:00Z')),false);
});
test('bridging a night is cheap',()=>{
  assert.equal((100000*bridgeCost(13.9)).toFixed(2),'15.87');
  assert.equal((100000*bridgeCost(92.2)).toFixed(2),'105.25');
});
test('requests and settlements are paired by the number in the memo',()=>{
  const tx=(memo,created_at,hash)=>({memo,created_at,hash});
  const {done,open}=pair([
    tx('LIQ|BENJI|aa','2026-12-18T22:32:00Z','r1'),tx('NAV 1.00|LIQ|BENJI|aa','2026-12-21T12:31:00Z','s1'),
    tx('LIQFL|BENJI|bb','2026-12-22T19:01:00Z','r2'),tx('NAV 1.00|LIQFL|BENJI|bb','2026-12-22T19:01:30Z','s2'),
    tx('LIQ|BENJI|cc','2026-12-23T01:02:00Z','r3'),                       // still waiting
    tx('PUR|BENJI|dd','2026-12-22T19:00:00Z','p1'),tx('NAV 1.00|PUR|BENJI|dd','2026-12-22T19:01:00Z','p2'),
    {created_at:'2026-12-22T19:00:00Z',hash:'dividend'},
  ]);
  assert.deepEqual(open,['cc']);
  assert.deepEqual(done.map(d=>[d.hours.toFixed(2),d.transactions]),[['61.98',['r1','s1']],['0.00',['r2','s2']]]);
});
