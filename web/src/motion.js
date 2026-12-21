import {Vector2, easeInOutCubic, easeOutCubic, clamp, map} from '@motion-canvas/core';

const reduced = matchMedia('(prefers-reduced-motion: reduce)');
function surface(canvas) {
  const width = canvas.clientWidth, height = canvas.clientHeight;
  const scale = Math.min(devicePixelRatio, 2);
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  const ctx = canvas.getContext('2d');
  ctx.scale(scale, scale);
  return {ctx,width,height};
}

function dot(ctx,x,y,size,color) {
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.arc(x,y,size,0,Math.PI * 2);
  ctx.fill();
}

// Interleaved families of paths meet at the order. The background is painted
// once per resize. Only the small overlay with travelling highlights animates.
export function backdrop(canvas) {
  let raf;
  const hero = canvas.parentElement;
  const glints = document.createElement('canvas');
  glints.setAttribute('aria-hidden','true');
  glints.style.cssText = 'position:absolute;inset:0;pointer-events:none;z-index:-1;width:100%';
  canvas.after(glints);
  function draw(intro) {
    cancelAnimationFrame(raf);
    const {ctx,width:w,height:h} = surface(canvas);
    glints.style.height = h + 'px';
    const light = surface(glints).ctx;
    let seed = 908;
    const rand = () => ((seed = seed*16807%2147483647)/2147483647);
    const narrow = w < 861;
    const anchor = Math.min(h * .7,document.querySelector('.fan').getBoundingClientRect().top - hero.getBoundingClientRect().top + (narrow?65:119));
    const amp = Math.min(1,w/1020,h/810) * (narrow?0.76:1);
    const lines = [];
    function stream(t,v,side,layer) {
      const x = side ? w*(1-t*.505) : w*t*.505;
      const a = side ? 1 : -1;
      const s = t + a*.028;
      const rise = (1-t) * (narrow ? -115 : -200);
      const y = layer === 0
        ? rise + 49*Math.sin(8.7*s+a*.74) - 120*Math.sin(4.4*s-.12) + v*(88*Math.sin(8*s-1.1)+50) + 40*v*v
        : rise - 60*Math.sin(8*s+a*.6) + 35*Math.sin(6*s) + v*(120*Math.cos(6*s-1.3)-48) - 10;
      return [x,anchor + y*amp];
    }
    for (const side of [0,1]) for (const layer of [1,0]) {
      const grad=ctx.createLinearGradient(side?w:0,0,w/2,0);
      grad.addColorStop(0,'#b41740');
      grad.addColorStop(.32,'#fe4465');
      grad.addColorStop(.57,'#bc143db0');
      grad.addColorStop(.85,'#f62e5d00');
      ctx.strokeStyle=grad;
      ctx.globalCompositeOperation='lighter';
      const rows=narrow?54:106;
      for(let i=0;i<=rows;i++){
        const v=i/rows*2-1;
        ctx.beginPath();
        for(let j=0;j<=155;j++) ctx.lineTo(...stream(j/155,v,side,layer));
        ctx.globalAlpha=(layer ? .32 : .58)*(.06+.28*Math.pow(Math.abs(v),3)+rand()*.065);
        ctx.lineWidth=i%10===0?1.2:.64;
        ctx.stroke();
        if(i===0 || i===rows){
          ctx.globalAlpha=.28;
          ctx.lineWidth=1;
          ctx.stroke();
          ctx.save();
          ctx.globalAlpha=.15;
          ctx.lineWidth=6;
          ctx.filter='blur(9px)';
          ctx.stroke();
          ctx.restore();
          lines.push({side,layer,v});
        }
      }
      ctx.globalAlpha=1;
      for(let i=0;i<190;i++){
        const [x,y]=stream(rand()*.7,rand()*2-1,side,layer);
        dot(ctx,x,y+(rand()-.5)*62,rand()*.85+.12,`rgba(255,111,138,${rand()*.6})`);
      }
    }
    ctx.globalCompositeOperation='source-over';
    for(let n=0;n<w*.45;n++){
      const x=rand()*w, y=rand()*anchor*1.32;
      const r=rand()**4;
      dot(ctx,x,y,.3+r*.8,`rgba(255,202,222,${.14+rand()*.48})`);
    }
    for(let n=0;n<14;n++){
      const x=rand()*w, y=rand()*anchor;
      if(y<100 || Math.abs(x-w/2)<Math.min(268,w*.36)) continue;
      const halo=ctx.createRadialGradient(x,y,0,x,y,12);
      halo.addColorStop(0,'#ffe8ee');halo.addColorStop(.1,'#ffc3d7a3');
      halo.addColorStop(.28,'#ff457121');halo.addColorStop(1,'#fc2d5400');
      dot(ctx,x,y,12,halo);
      ctx.fillStyle='#ffd3e384';
      ctx.fillRect(x-.35,y-4,.7,8);
      ctx.fillRect(x-4,y-.35,8,.7);
    }
    if(!intro || reduced.matches) return;
    const start = performance.now();
    function paint(now){
      light.clearRect(0,0,w,h);
      if(reduced.matches) return;
      lines.forEach(({side,layer,v},index)=>{
        const u=clamp(0,1,(now-start-index*132)/2300);
        if(u<=0 || u>=1) return;
        const t=easeInOutCubic(u);
        for(let j=0;j<24;j++) {
          const [x,y]=stream(t-j*.002,v,side,layer);
          dot(light,x,y,1.3-j/22,`rgba(255,206,219,${(1-j/24)*(1-t)})`);
        }
      });
      if(now-start<3300) raf=requestAnimationFrame(paint);
    }
    raf=requestAnimationFrame(paint);
  }
  let first=true;
  new ResizeObserver(()=>{draw(first);first=false}).observe(canvas);
}

// Cubic Bezier interpolation using Motion Canvas vectors. The stroke advances
// only along a fill or refund. A revoked route never carries the token.
function bezier(a,b,c,d,t) {
  const mix = (x,y) => Vector2.lerp(x,y,t);
  const mid = mix(b,c);
  return mix(mix(mix(a,b),mid),mix(mid,mix(c,d)));
}

export function routeDiagram(canvas) {
  let raf, state = 0;
  const plans=[
    ['600','200','0'], ['Revoked','On hold','On hold'],
    ['Revoked','400','400'], ['594','0','192']
  ];
  function draw(animate) {
    cancelAnimationFrame(raf);
    const {ctx,width:w,height:h} = surface(canvas);
    const refund=state===3;
    const small=w<440;
    const fromX=small?63:94;
    const toX=w-(small?121:170);
    const offset = new Vector2(fromX+25,h/2);
    const start=performance.now();
    function label(text,x,y,color='#f4e9ee',size=14,align='left'){
      ctx.textAlign=align;
      ctx.textBaseline='middle';
      ctx.font=`500 ${size}px Inter, sans-serif`;
      ctx.fillStyle=color;
      ctx.fillText(text,x,y);
    }
    function paint(now){
      const progress=animate && !reduced.matches ? clamp(0,1,(now-start)/1250) : 1;
      const grow=easeOutCubic(progress);
      ctx.clearRect(0,0,w,h);
      for(let i=0;i<3;i++) {
        const y=h/2+(i-1)*70;
        const end=new Vector2(toX,y);
        const a=new Vector2(map(offset.x,toX,.45),h/2);
        const b=new Vector2(map(offset.x,toX,.55),y);
        const data=plans[state][i], active=Number(data)>0;
        const color=active?'#f785a2':'#665765';
        ctx.beginPath();ctx.moveTo(offset.x,offset.y);
        ctx.bezierCurveTo(a.x,a.y,b.x,b.y,end.x,end.y);
        ctx.strokeStyle='#45343f';ctx.lineWidth=1.5;
        ctx.setLineDash(active?[]:[4,5]);ctx.stroke();ctx.setLineDash([]);
        if(active){
          const t=easeInOutCubic(clamp(0,1,progress*1.4-.14*i));
          ctx.beginPath();ctx.moveTo(offset.x,offset.y);
          for(let j=1;j<=60;j++){
            const p=bezier(offset,a,b,end,t*j/60);
            ctx.lineTo(p.x,p.y);
          }
          ctx.strokeStyle=color;ctx.lineWidth=2;ctx.stroke();
          const point=bezier(offset,a,b,end,t);
          dot(ctx,point.x,point.y,9,'#e9255545');
          dot(ctx,point.x,point.y,3.5,'white');
        }
        dot(ctx,end.x,y,4,color);
        label(`Buyer ${'ABC'[i]}`,end.x+12,y-10,'#e8e1ea',small?13:15);
        label(active || data==='0' ? data+(refund?' tUSD':' tBILL') : data,end.x+12,y+11,
          data==='Revoked'?'#ffafbe':'#bcb4c2',small?12:14);
      }
      dot(ctx,offset.x,offset.y,10+grow*5,'#451125');
      dot(ctx,offset.x,offset.y,6,'#ffb8c8');
      label(refund?'Escrow':'Seller',offset.x-26,h/2-11,'#fff',small?13:15,'right');
      label(refund?'786 tUSD':'800 tBILL',offset.x-26,h/2+11,'#d8bcc8',small?12:14,'right');
      if(progress<1) raf=requestAnimationFrame(paint);
    }
    paint(start);
  }
  new ResizeObserver(()=>draw(false)).observe(canvas);
  document.fonts.ready.then(()=>draw(false));
  return index=>{state=index;draw(true)};
}
