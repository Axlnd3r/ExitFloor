// When does a BENJI redemption settle? The prospectus says "normal business hours on business
// days". The exact times were read off the ledger: evidence/benji-redemptions-20261223.md.
// The test replays every recorded case.
export const NEW_YORK='America/New_York';
const HOUR=36e5, DAY=24*HOUR;
const CLOSES=17, MORNING=[7,31];
const parts=new Intl.DateTimeFormat('en-US',{timeZone:NEW_YORK,hourCycle:'h23',year:'numeric',month:'numeric',
  day:'numeric',hour:'numeric',minute:'numeric'});

export function newYork(date){
  const p=Object.fromEntries(parts.formatToParts(date).map(({type,value})=>[type,Number(value)]));
  const day=new Date(Date.UTC(p.year,p.month-1,p.day));
  return {day,weekday:day.getUTCDay(),hour:p.hour,minute:p.minute};
}
// The instant of a wall-clock time in New York. `day` is a UTC midnight that names the date.
function instant(day,[hour,minute]){
  for(const offset of [5,4]){
    const guess=new Date(day.getTime()+(hour+offset)*HOUR+minute*60000);
    if(newYork(guess).hour===hour) return guess;
  }
  throw Error('This time does not exist in New York.');
}

function easter(year){
  const a=year%19, b=Math.floor(year/100), c=year%100, h=(19*a+b-Math.floor(b/4)-Math.floor((b-Math.floor((b+8)/25)+1)/3)+15)%30;
  const l=(32+2*(b%4)+2*Math.floor(c/4)-h-c%4)%7, m=Math.floor((a+11*h+22*l)/451), n=h+l-7*m+114;
  return Date.UTC(year,Math.floor(n/31)-1,n%31+1);
}
// The fund opens only when both the New York Stock Exchange and the Federal Reserve Bank of
// New York do. A holiday on a Sunday is kept on Monday by both, one on a Saturday is kept on
// Friday by the exchange, except New Year's Day.
export function fundHoliday(day){
  const month=day.getUTCMonth()+1, date=day.getUTCDate(), weekday=day.getUTCDay(), week=Math.ceil(date/7);
  const exchange=[[1,1],[6,19],[7,4],[12,25]], both=[...exchange,[11,11]];
  const falls=(list,shift)=>{
    const other=new Date(day.getTime()+shift*DAY);
    return list.some(([m,d])=>m===other.getUTCMonth()+1 && d===other.getUTCDate());
  };
  if(falls(both,0)) return true;
  if(weekday===5) return falls(exchange.slice(1),1) || day.getTime()===easter(day.getUTCFullYear())-2*DAY;
  if(weekday===4) return month===11 && week===4;
  if(weekday!==1) return false;
  return falls(both,-1) || ([1,2].includes(month) && week===3) || (month===5 && date>24) ||
    (month===9 && week===1) || (month===10 && week===2);
}
const works=day=>![0,6].includes(day.getUTCDay()) && !fundHoliday(day);
// The fund may close early around holidays. The prospectus names these days for 2026.
export function mayCloseEarly(now){
  const {day}=newYork(now), month=day.getUTCMonth()+1, date=day.getUTCDate();
  return (month===12 && [24,31].includes(date)) || (month===11 && day.getUTCDay()===5 && date>22 && date<30);
}

// `open` means that a request made now settles within minutes. Otherwise `at` says when.
export function redemption(now=new Date()){
  const {day,hour}=newYork(now);
  if(works(day) && hour<CLOSES) return {open:true,at:now,hours:0};
  let next=new Date(day.getTime()+DAY);
  while(!works(next)) next=new Date(next.getTime()+DAY);
  const at=instant(next,MORNING);
  return {open:false,at,hours:(at-now)/HOUR};
}

export function parseRecord(csv){
  return csv.trim().split('\n').slice(1).map(line=>{
    const [requested,settled]=line.split(',').map(t=>t?new Date(t):null);
    return {requested,settled,hours:settled?(settled-requested)/HOUR:0};
  });
}
export function describeRecord(record){
  const slow=record.filter(r=>r.settled).map(r=>r.hours).sort((a,b)=>a-b);
  const weekend=record.filter(r=>[0,6].includes(newYork(r.requested).weekday));
  return {total:record.length,waited:slow.length,median:slow[Math.floor(slow.length/2)],longest:slow.at(-1),
    overDay:slow.filter(h=>h>24).length,weekend:weekend.length,weekendAtOnce:weekend.filter(r=>!r.settled).length,
    days:new Set(record.map(r=>newYork(r.requested).day.getTime())).size};
}
// The share of hours in which a request has to wait.
export function closedShare(from,to){
  let closed=0, all=0;
  for(let time=from.getTime();time<to.getTime();time+=HOUR,all++) if(!redemption(new Date(time)).open) closed++;
  return closed/all;
}
