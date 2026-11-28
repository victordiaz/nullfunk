// ---- helpers ----
const NS="http://www.w3.org/2000/svg";
const lerp=(a,b,x)=>a+(b-a)*x, clamp=(x,a=0,b=1)=>Math.min(b,Math.max(a,x));
const cen=b=>[b.x+b.width/2,b.y+b.height/2];
const T=(w,s)=>w.setAttribute("transform",s);
const about=(c,inner)=>`translate(${c[0]} ${c[1]}) ${inner} translate(${-c[0]} ${-c[1]})`;
// each rig: name, knobs [label, default], roles {label:role 0..4}, setup(ctx) -> state, frame(ctx,st,K,t,dt)
const RIGS=[
{name:"spring",knobs:[["length",.35],["coils",.4],["girth",.4],["bounce",.3]],
 roles:{hook:3,coil:0},
 setup(c){const coils=c.by("coil").sort((a,b)=>a.c[1]-b.c[1]),hooks=c.by("hook").sort((a,b)=>a.c[1]-b.c[1]);
  const pitch=(coils.at(-1).c[1]-coils[0].c[1])/(coils.length-1),tpl=coils[coils.length>>1];
  coils.forEach(p=>p.w.style.display="none");const pool=[...Array(48)].map(()=>c.clone(tpl));
  return {coils,hooks,pitch,tpl,pool,top:coils[0].c[1],span:coils.at(-1).c[1]-coils[0].c[1]}},
 frame(c,s,K,t){const n=Math.round(lerp(4,48,K.coils)),st=lerp(.35,2.6,K.length)*(1+K.bounce*.45*Math.sin(t*5)),g=lerp(.4,2.2,K.girth);
  const cx=s.tpl.c[0];
  s.pool.forEach((w,i)=>{w.style.display=i<n?"":"none";if(i<n){const y=s.top+i*s.pitch*st*(16/n)*Math.max(1,n/16);
    T(w,`translate(${cx} ${y}) scale(${g} ${Math.min(1.4,st)}) translate(${-cx} ${-s.tpl.c[1]})`)}});
  const end=s.top+(n-1)*s.pitch*st*Math.max(1,n/16)*(16/n);
  T(s.hooks[0].w,about([cx,s.hooks[0].c[1]],`scale(${Math.sqrt(g)})`));
  T(s.hooks[1].w,`translate(0 ${end-s.top-s.span})`+about([cx,s.hooks[1].c[1]],`scale(${Math.sqrt(g)})`));
  c.fitY(s.hooks[0].bb.y,end+(s.hooks[1].bb.y+s.hooks[1].bb.height-s.top-s.span))}},
{name:"tape",knobs:[["speed",.55],["balance",.5],["gap",.3],["size",.5]],
 roles:{rim:4,"center hub":2,"inner hub":2,"magnetic tape":3,"cassette tape":3,spoke:0,"mounting hole":1,"hub hole":1},
 setup(c){const rims=c.by("rim").sort((a,b)=>a.c[0]-b.c[0]);const C=rims.map(r=>r.c),R=rims[0].bb.width/2;
  c.parts.forEach(p=>{p.reel=p.label=="cassette tape"?-1:(Math.hypot(p.c[0]-C[0][0],p.c[1]-C[0][1])<Math.hypot(p.c[0]-C[1][0],p.c[1]-C[1][1])?0:1)});
  return {C,R,ang:[0,0],link:c.by("cassette tape")[0],d0:C[1][0]-C[0][0]}},
 frame(c,s,K,t,dt){const sz=lerp(.6,1.3,K.size),gap=lerp(-.15,1.2,K.gap)*s.R,v=lerp(-4,4,K.speed);
  const fill=[lerp(.55,1,1-K.balance),lerp(.55,1,K.balance)];
  [0,1].forEach(r=>s.ang[r]+=dt*v*60/(fill[r])*(1+.04*Math.sin(t*9)));
  c.parts.forEach(p=>{if(p.reel<0)return;const r=p.reel,dx=r?gap:-gap,k=p.label=="magnetic tape"?fill[r]:1;
   T(p.w,`translate(${dx} 0)`+about(s.C[r],`rotate(${s.ang[r]}) scale(${sz*k})`))});
  if(s.link){const m=[(s.C[0][0]+s.C[1][0])/2,s.link.c[1]];T(s.link.w,about(m,`scale(${(s.d0+2*gap)/s.d0} ${sz})`))}
  c.fitX(s.C[0][0]-gap-s.R*sz,s.C[1][0]+gap+s.R*sz)}},
{name:"vu",knobs:[["level",.45],["signal",.6],["damping",.5],["glow",.4]],
 roles:{housing:4,"dial face":2,bezel:4,button:3,arc:3,needle:0,frame:2,"tick mark":3},
 setup(c){const n=c.by("needle")[0],b=n.bb,piv=[b.x+b.width,b.y+b.height];
  return {n,piv,a0:Math.atan2(b.y-piv[1],b.x-piv[0])*180/Math.PI,val:.4,face:c.by("dial face")[0],led:c.by("button")[0]}},
 frame(c,s,K,t,dt){const sig=K.signal*(.5*Math.sin(t*7.3)*Math.sin(t*1.9)+.35*Math.sin(t*23.1)*Math.abs(Math.sin(t*.7))+ .25*(Math.random()-.5));
  const target=clamp(K.level+sig*.6),k=lerp(.6,.03,K.damping);s.val+=(target-s.val)*k;
  const rot=about(s.piv,`rotate(${-90+lerp(-48,48,s.val)-s.a0})`);T(s.n.w,rot);c.by("tick mark").forEach(p=>{if(p.bb.height>s.n.bb.height*.5)T(p.w,rot)});
  c.tint(s.led,s.val>.85?"#ff6a13":null,s.val>.85?1:.35+K.glow*.3);
  c.glow(s.face,K.glow*(.4+s.val))}},
{name:"tombola",knobs:[["balls",.35],["spin",.7],["gravity",.35],["size",.2]],
 roles:{"bouncing ball":-1,"outer wall":4,"inner wall":2},
 setup(c){const walls=c.parts.filter(p=>p.label.includes("wall"));const ctr=[walls.reduce((a,p)=>a+p.c[0],0)/walls.length,walls.reduce((a,p)=>a+p.c[1],0)/walls.length];
  const inner=c.by("inner wall"),R=Math.min(...inner.map(p=>Math.hypot(p.c[0]-ctr[0],p.c[1]-ctr[1])))*.97;
  const tpls=c.by("bouncing ball");tpls.forEach(p=>p.w.style.display="none");
  const balls=[...Array(40)].map((_,i)=>{const tp=tpls[i%tpls.length];return {tp,w:c.clone(tp),p:[(Math.random()-.5)*R,(Math.random()-.5)*R],v:[0,0],r0:tp.bb.width/2}});
  return {walls,ctr,R,balls,ang:0}},
 frame(c,s,K,t,dt){const n=Math.round(lerp(1,40,K.balls)),om=lerp(-3,3,K.spin),g=lerp(0,2400,K.gravity),sz=lerp(.5,2.2,K.size);
  s.ang+=om*dt*57.3;s.walls.forEach(p=>T(p.w,about(s.ctr,`rotate(${s.ang})`)));
  for(let i=0;i<n;i++)for(let j=i+1;j<n;j++){const A=s.balls[i],B=s.balls[j],dx=B.p[0]-A.p[0],dy=B.p[1]-A.p[1],d=Math.hypot(dx,dy)||1,m=(A.r0+B.r0)*sz;if(d<m){const o=(m-d)/2,nx=dx/d,ny=dy/d;A.p[0]-=nx*o;A.p[1]-=ny*o;B.p[0]+=nx*o;B.p[1]+=ny*o;const rv=(B.v[0]-A.v[0])*nx+(B.v[1]-A.v[1])*ny;if(rv<0){A.v[0]+=rv*nx*.9;A.v[1]+=rv*ny*.9;B.v[0]-=rv*nx*.9;B.v[1]-=rv*ny*.9}}}
  s.balls.forEach((b,i)=>{b.w.style.display=i<n?"":"none";if(i>=n)return;const r=b.r0*sz;
   b.v[1]+=g*dt;b.p[0]+=b.v[0]*dt;b.p[1]+=b.v[1]*dt;const d=Math.hypot(...b.p),lim=s.R-r;
   if(d>lim){const nx=b.p[0]/d,ny=b.p[1]/d,vn=b.v[0]*nx+b.v[1]*ny;b.p=[nx*lim,ny*lim];
    if(vn>0){b.v[0]-=1.85*vn*nx;b.v[1]-=1.85*vn*ny;b.v[0]+=-ny*om*s.R*.15;b.v[1]+=nx*om*s.R*.15}}
   b.rr=r;T(b.w,`translate(${s.ctr[0]+b.p[0]-b.tp.c[0]} ${s.ctr[1]+b.p[1]-b.tp.c[1]})`+about(b.tp.c,`scale(${sz})`))})}},
{name:"flower",knobs:[["bloom",.5],["petal",.45],["pistil",.4],["sway",.3]],
 roles:{petal:0,"petal tip":2,sepal:1,filament:3,anther:3,"center stripe":2},
 setup(c){const sep=c.by("sepal"),ctr=[sep.reduce((a,p)=>a+p.c[0],0)/sep.length,sep.reduce((a,p)=>a+p.c[1],0)/sep.length];
  const petals=c.by("petal");petals.forEach(p=>p.a=Math.atan2(p.c[1]-ctr[1],p.c[0]-ctr[0]));
  const mean=Math.atan2(petals.reduce((a,p)=>a+Math.sin(p.a),0),petals.reduce((a,p)=>a+Math.cos(p.a),0));
  c.parts.forEach(p=>{if(["petal tip","center stripe"].includes(p.label)){let best=petals[0],bd=1e9;petals.forEach(q=>{const d=Math.hypot(q.c[0]-p.c[0],q.c[1]-p.c[1]);if(d<bd){bd=d;best=q}});p.follow=best}});
  return {ctr,petals,mean}},
 frame(c,s,K,t){const bl=lerp(-.6,1.6,K.bloom),L=lerp(.45,1.8,K.petal),pi=lerp(.2,2.2,K.pistil),sw=K.sway*12*Math.sin(t*1.3);
  const da=p=>{let d=p.a-s.mean;d=Math.atan2(Math.sin(d),Math.cos(d));return d*bl*57.3*.6+sw*(1+.3*Math.sin(t*2+p.a))};
  c.parts.forEach(p=>{const q=p.label=="petal"?p:p.follow;
   if(q)T(p.w,about(s.ctr,`rotate(${da(q)}) scale(${L})`));
   else if(["filament","anther"].includes(p.label))T(p.w,about(s.ctr,`rotate(${sw*.5}) scale(${pi})`));
   else T(p.w,about(s.ctr,`rotate(${sw*.3})`))})}},
{name:"rocket",knobs:[["length",.3],["fins",.4],["thrust",.5],["lift",.2]],
 roles:{fuselage:2,fin:3,"nose cone":0},
 setup(c){const body=c.union(c.by("fuselage")),fins=c.by("fin"),nose=c.by("nose cone")[0];
  const fl=document.createElementNS(NS,"path");fl.setAttribute("fill","#ff6a13");const fl2=fl.cloneNode();fl2.setAttribute("fill","#ffd400");
  const fg=document.createElementNS(NS,"g");fg.append(fl,fl2);c.layer.prepend(fg);
  return {body,fins,nose,fl,fl2,fg,cx:body.x+body.width/2,bot:body.y+body.height,alt:0}},
 frame(c,s,K,t,dt){const Lf=lerp(.6,2.2,K.length),fw=lerp(.4,2.4,K.fins),th=K.thrust,H=s.body.height;
  const lift=K.lift*H*1.2,shake=th*6*(Math.random()-.5);const up=`translate(${shake} ${-lift})`;
  c.by("fuselage").forEach(p=>T(p.w,up+about([s.cx,s.bot],`scale(1 ${Lf})`)));
  T(s.nose.w,up+`translate(0 ${-(Lf-1)*H})`);
  s.fins.forEach(p=>T(p.w,up+about([s.cx,p.bb.y],`scale(${fw} ${Math.sqrt(fw)})`)));
  const w=s.body.width*.32,len=th*H*.9*(1+.18*Math.sin(t*31)+.1*Math.random());
  const fp=(k)=>`M${s.cx-w*k} ${s.bot} Q${s.cx} ${s.bot+len*k*1.4} ${s.cx} ${s.bot+len*k} Q${s.cx} ${s.bot+len*k*1.4} ${s.cx+w*k} ${s.bot} Z`;
  s.fl.setAttribute("d",fp(1));s.fl2.setAttribute("d",fp(.55));T(s.fg,up);s.fg.style.display=th>.02?"":"none";
  c.fitY(s.body.y-(Lf-1)*H-lift-s.nose.bb.height,s.bot+len*1.4-lift)}},
{name:"planet",knobs:[["tilt",.4],["rings",.5],["moons",.3],["orbit",.4]],
 roles:{planet:3,"inner ring":2,"outer ring":4,moon:1},
 setup(c){const pl=c.union(c.by("planet")),ctr=cen(pl);const tpls=c.by("moon");tpls.forEach(p=>p.w.style.display="none");
  const back=document.createElementNS(NS,"g");c.layer.prepend(back);
  const moons=[...Array(14)].map((_,i)=>{const tp=tpls[i%tpls.length],w=c.clone(tp);return {tp,w,ph:i*2.4,r:1.25+((i*0.618)%1)*0.9,sp:.6+((i*.37)%1)}});
  return {ctr,R:pl.width/2,moons,back,front:c.layer,ph:0}},
 frame(c,s,K,t,dt){const tilt=lerp(.08,1,K.tilt),rs=lerp(.5,1.5,K.rings),n=Math.round(lerp(0,14,K.moons)),om=lerp(-1.5,1.5,K.orbit);s.ph+=om*dt;
  c.parts.forEach(p=>{if(p.label.includes("ring"))T(p.w,about(s.ctr,`rotate(${(K.tilt-.4)*30}) scale(${rs} ${rs*tilt/lerp(.08,1,.4)})`))});
  s.moons.forEach((m,i)=>{m.w.style.display=i<n?"":"none";if(i>=n)return;const a=m.ph+s.ph*m.sp,x=Math.cos(a)*s.R*m.r*rs,y=Math.sin(a)*s.R*m.r*rs*tilt*.6;
   const behind=Math.sin(a)<0;(behind?s.back:s.front).appendChild(m.w);
   T(m.w,`translate(${s.ctr[0]+x-m.tp.c[0]} ${s.ctr[1]+y-m.tp.c[1]})`+about(m.tp.c,`scale(${behind?.8:1.15})`))})}},
{name:"speaker",knobs:[["pump",.5],["tempo",.45],["waves",.5],["size",.5]],
 roles:{"speaker cone":4,"speaker frame":2,surround:0,"dust cap":3,"sound wave":0,"mounting screw":1},
 setup(c){const cone=c.by("speaker cone")[0],ctr=cone.c;const waves=c.by("sound wave").map(p=>({p,side:Math.sign(p.c[0]-ctr[0]),d:Math.abs(p.c[0]-ctr[0])}));
  const dmin=Math.min(...waves.map(w=>w.d)),dmax=Math.max(...waves.map(w=>w.d));waves.forEach(w=>w.f=(w.d-dmin)/(dmax-dmin||1));
  return {ctr,waves,dmin,dmax,beat:0}},
 frame(c,s,K,t,dt){const bpm=lerp(60,180,K.tempo);s.beat+=dt*bpm/60;const ph=s.beat%1,env=Math.exp(-ph*6);
  const sz=lerp(.6,1.3,K.size),ex=1+K.pump*.12*env;
  c.parts.forEach(p=>{if(p.label=="sound wave")return;
   const k=["speaker cone","dust cap","surround"].includes(p.label)?ex*(p.label=="dust cap"?1+K.pump*.08*env:1):1;T(p.w,about(s.ctr,`scale(${sz*k})`))});
  const spread=lerp(.4,2.5,K.waves);
  s.waves.forEach(w=>{const f=(w.f+ph)%1;const target=(s.dmin*sz)+f*(s.dmax-s.dmin)*spread;
   T(w.p.w,`translate(${w.side*(target-w.d)} 0)`+about(w.p.c,`scale(${sz*(1+f*.5)})`));w.p.w.style.opacity=(1-f)*(0.3+0.7*env)})}},
];
