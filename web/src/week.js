// One week of opening hours, with every recorded redemption request on it.
import csv from '../../evidence/benji-redemptions-20261223.csv';
import {newYork, parseRecord} from './hours.mjs';

const box=document.querySelector('#week'), rows=document.querySelector('#week-table tbody');
const days=['Sun','Mon','Tue','Wed','Thu','Fri','Sat'], order=[1,2,3,4,5,6,0];
const LEFT=38, ROW=34, BOTTOM=22, CLOSES=17;
const record=parseRecord(csv).map((r,i)=>{
  const {weekday,hour,minute}=newYork(r.requested);
  // Spread requests over the row so that equal minutes stay visible.
  return {...r,weekday,time:hour+minute/60,shift:((i*7)%19-9)*1.25};
});
const node=(name,attributes,text)=>{
  const element=document.createElementNS('http://www.w3.org/2000/svg',name);
  for(const [key,value] of Object.entries(attributes)) element.setAttribute(key,value);
  if(text) element.textContent=text;
  return element;
};
const wait=hours=>hours<1.95?`${Math.round(hours*60)} minutes`:`${Math.round(hours)} hours`;
const median=list=>list.sort((a,b)=>a-b)[Math.floor(list.length/2)];

const tip=document.createElement('div');
tip.className='tip';
tip.hidden=true;
let drawn=0, marks=[];
function draw(){
  const width=Math.round(box.clientWidth);
  if(!width || width===drawn) return;
  drawn=width;
  const height=ROW*7+BOTTOM, x=t=>LEFT+t/24*(width-LEFT-6), y=weekday=>order.indexOf(weekday)*ROW;
  const svg=node('svg',{viewBox:`0 0 ${width} ${height}`,role:'img',
    'aria-label':'Redemption requests by weekday and hour in New York. Requests on weekdays before 5 PM settled within minutes. All others had to wait.'});
  svg.append(node('rect',{class:'open',x:x(0),y:0,width:x(CLOSES)-x(0),height:ROW*5}));
  for(const weekday of order) svg.append(
    node('line',{class:'rule',x1:x(0),x2:x(24),y1:y(weekday)+ROW,y2:y(weekday)+ROW}),
    node('text',{x:0,y:y(weekday)+ROW/2+4},days[weekday]));
  for(const [time,label,anchor] of [[0,'12 AM','start'],[6,'6 AM','middle'],[12,'Noon','middle'],[CLOSES,'5 PM','middle'],[24,'12 AM','end']])
    svg.append(node('text',{x:x(time),y:height-4,'text-anchor':anchor},label));
  marks=record.map(r=>{
    const cx=x(r.time), cy=y(r.weekday)+ROW/2+r.shift;
    const mark=r.settled ? node('path',{d:`M${cx} ${cy-5}l5 5-5 5-5-5z`}) : node('circle',{cx,cy,r:4});
    svg.append(mark);
    return {r,cx,cy,mark};
  });
  box.replaceChildren(svg,tip);
}
let picked;
function point(event){
  const frame=box.firstElementChild.getBoundingClientRect(), px=event.clientX-frame.left, py=event.clientY-frame.top;
  const near=marks.map(m=>({m,d:Math.hypot(m.cx-px,m.cy-py)})).sort((a,b)=>a.d-b.d)[0];
  picked?.mark.classList.remove('picked');
  picked=near.d<24?near.m:undefined;
  tip.hidden=!picked;
  if(!picked) return;
  picked.mark.classList.add('picked');
  const title=document.createElement('strong');
  title.textContent=picked.r.settled?`Waited ${wait(picked.r.hours)}`:'Settled within minutes';
  const asked=new Intl.DateTimeFormat('en-US',{timeZone:'America/New_York',weekday:'short',day:'numeric',month:'short',
    hour:'numeric',minute:'2-digit'}).format(picked.r.requested);
  tip.replaceChildren(title,`Asked ${asked}`);
  tip.style.left=Math.min(Math.max(picked.cx-70,0),drawn-tip.offsetWidth)+'px';
  tip.style.top=(picked.cy<70?picked.cy+14:picked.cy-tip.offsetHeight-12)+'px';
}
box.addEventListener('pointermove',point);
box.addEventListener('pointerdown',point);
box.addEventListener('pointerleave',()=>{tip.hidden=true;picked?.mark.classList.remove('picked');picked=undefined});

for(const weekday of order){
  const all=record.filter(r=>r.weekday===weekday), slow=all.filter(r=>r.settled);
  const row=document.createElement('tr');
  for(const text of [days[weekday],all.length,slow.length,wait(median(slow.map(r=>r.hours)))]){
    const cell=document.createElement('td');
    cell.textContent=text;
    row.append(cell);
  }
  rows.append(row);
}
new ResizeObserver(draw).observe(box);
draw();
