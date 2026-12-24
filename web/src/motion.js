import {easeInOutCubic, clamp} from '@motion-canvas/core';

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
