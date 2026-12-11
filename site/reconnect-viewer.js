import { bindRendererClock, openingSecond } from "./viewer-links.js";

// A dependency-free perspective preview of the paired Rust simulation logs.
const modes = ["partition", "independent"];
const colors = ["#90e8ff", "#ffbc83"];
const $ = (id) => document.getElementById(id);
const scenes = Object.fromEntries(modes.map((name) => {
  const box = $(name), canvas = box.querySelector("canvas");
  return [name, {box, canvas, ctx: canvas.getContext("2d"),
    status: $(name + "-status"), err: box.querySelector("[data-error]"),
    missing: box.querySelector("[data-missing]"), recovery: box.querySelector("[data-recovery]")}];
}));
const mobileScores = Object.fromEntries(modes.map((mode) => [
  mode, Object.fromEntries(["error", "missing", "recovery"].map((field) => [
    field, document.querySelector(`[data-mobile-score="${mode} ${field}"]`),
  ])),
]));
const state = { t: 0, playing: false, camera: "guided", yaw: .4, pitch: .57, mobile: "partition" };
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
let recordings;
let previousTime;
const subscribers = new Set();
let cached;
function notify() {
  const second = Math.round(state.t);
  if (cached?.second === second && cached.camera === state.camera &&
      cached.playing === state.playing && cached.mobile === state.mobile) return;
  cached = {second, camera: state.camera, playing: state.playing, mobile: state.mobile};
  subscribers.forEach(listener => listener());
}
const clamp = (n, lo, hi) => Math.max(lo, Math.min(hi, n));
const sub = (a, b) => a.map((x, i) => x - b[i]);
const dot = (a, b) => a.reduce((sum, x, i) => sum + x * b[i], 0);
const cross = (a, b) => [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const norm = (a) => a.map(x => x / (Math.hypot(...a) || 1));
const mix = (a, b, t) => a.map((x, i) => x + (b[i]-x)*t);
const ocean = (x, north, depth = 0) => [(x-5000)/1000, -depth/250, (north-5000)/1000];
const clock = (time) => [Math.floor(time/60), Math.floor(time%60)].map(x => String(x).padStart(2,"0")).join(":");
const plumeMove = 1200;
const near = .3;
// Same shot times and subjects as the Bevy preview. Both panes use one clock.
const shots = [
  [0, "fleet", [6,4.4,8]],
  [240, 1, [-1.12,-.20,1.36]],
  [320, 1, [-1,-.17,1.42]],
  [620, 1, [.15,-.22,1.62]],
  [940, 1, [1.17,-.20,1.22]],
  [1080, "fleet", [-1.1,2.8,6.1]],
  [plumeMove, "plume", [-.85,-.85,1.50]],
  [1750, "plume", [.63,-.83,1.43]],
  [2120, "plume", [1.37,-.79,.85]],
  [2400, "fleet", [-.25,3.5,6.6]],
  [2680, 4, [1.02,-.20,1.30]],
  [3260, 4, [-.64,-.22,1.47]],
  [3600, "fleet", [-5.9,4.4,8.1]],
];

function sample(frames, t, point) {
  const i = Math.floor(t / 10), next = Math.min(i + 1, frames.length - 1);
  return mix(point(frames[i]), point(frames[next]), (t % 10) / 10);
}

function gliderPosition(frames, t, i) {
  return sample(frames, t, frame => ocean(...frame[2][i].slice(0,3)));
}

function shotPose([, subject, offset], t, frames) {
  const look = subject === "fleet" ? [0,-.62,0] :
    // Look toward the destination before the recorded marker moves there.
    subject === "plume" ? sample(frames, Math.max(plumeMove, t), f => ocean(f[0],f[1],85)) :
    gliderPosition(frames, t, subject);
  const eye = look.map((v, i) => v + offset[i]);
  eye[1] = Math.max(-1.53, eye[1]);
  return [eye, look];
}

function getCamera(t, frames) {
  if (state.camera === "top") return [[0,16,0.1],[0,0,0]];
  if (state.camera === "orbit") {
    const y = Math.sin(state.pitch) * 13;
    const h = Math.cos(state.pitch) * 13;
    return [[Math.sin(state.yaw)*h,y,Math.cos(state.yaw)*h],[0,-.55,0]];
  }
  const next = Math.max(1, shots.findIndex(shot => shot[0] >= t));
  const a = shots[next-1], b = shots[next];
  const q = clamp((t-a[0])/(b[0]-a[0]),0,1);
  const ease = q*q*(3-2*q);
  const [eyeA, lookA] = shotPose(a, t, frames), [eyeB, lookB] = shotPose(b, t, frames);
  return [mix(eyeA,eyeB,ease),mix(lookA,lookB,ease)];
}

function projector(t, frames, width, height) {
  const [eye, target] = getCamera(t, frames), forward=norm(sub(target,eye));
  const right=norm(cross(forward,[0,1,0])), up=norm(cross(right,forward));
  const focal = Math.min(width * 1.04, height * 1.35);
  return (p) => {
    const offset=sub(p,eye), z=dot(offset,forward), distance=Math.max(near,z);
    return [width*.5+dot(offset,right)*focal/distance,height*.51-dot(offset,up)*focal/distance,z];
  };
}

function nearIntersection(a, b) {
  const t = (near-a[2])/(b[2]-a[2]);
  return [0,1].map(i => ((1-t)*a[i]*Math.max(near,a[2]) + t*b[i]*Math.max(near,b[2])) / near);
}

function path(ctx, points, color, width=1, dash=[]) {
  if (points.length < 2) return;
  ctx.beginPath();
  let penDown = false;
  for (let i=1; i<points.length; i++) {
    const a=points[i-1], b=points[i], frontA=a[2]>=near, frontB=b[2]>=near;
    if (!frontA && !frontB) { penDown=false; continue; }
    if (!penDown) {
      const start = frontA ? a : nearIntersection(a,b);
      ctx.moveTo(start[0], start[1]);
    }
    const end = frontB ? b : nearIntersection(a,b);
    ctx.lineTo(end[0], end[1]);
    penDown=frontB;
  }
  ctx.strokeStyle=color;
  ctx.lineWidth=width;
  ctx.setLineDash(dash);
  ctx.stroke();
  ctx.setLineDash([]);
}

function circle(ctx, p, radius, color, outline=false) {
  if (p[2] < near) return;
  ctx.beginPath();
  ctx.arc(p[0],p[1],radius,0,2*Math.PI);
  if(outline){ctx.strokeStyle=color;ctx.lineWidth=1.3;ctx.stroke();}else{ctx.fillStyle=color;ctx.fill();}
}

function drawOcean(ctx, p, frame, width, height) {
  const water=ctx.createLinearGradient(0,0,0,height);
  water.addColorStop(0,"#12394b"); water.addColorStop(.55,"#102b3d"); water.addColorStop(1,"#071725");
  ctx.fillStyle=water;ctx.fillRect(0,0,width,height);
  const rim=[[-5,0,-5],[5,0,-5],[5,0,5],[-5,0,5],[-5,0,-5]];
  path(ctx,rim.map(p),"#65afcc6b");
  path(ctx,rim.map(([x,_,z])=>p([x,-1.65,z])),"#4f839562");
  for(const [x,_,z] of rim.slice(0,4))path(ctx,[p([x,0,z]),p([x,-1.65,z])],"#4f839552");
  for(let i=-5;i<=5;i++){
    path(ctx,[p([i,-1.65,-5]),p([i,-1.65,5])],"#57859a40");
    path(ctx,[p([-5,-1.65,i]),p([5,-1.65,i])],"#57859a40");
  }
  const center=ocean(frame[0],frame[1],85), screen=p(center);
  if (screen[2] < near) return;
  const span=clamp(Math.min(width*1.04, height*1.35)*.68/screen[2],10,Math.min(width,height)*.64);
  const ring=(radius)=>Array.from({length:41},(_,i)=>{
    const angle=i*Math.PI/20;
    return p([center[0]+radius*Math.cos(angle),center[1],center[2]+radius*Math.sin(angle)]);
  });
  path(ctx,ring(.82),"#9cfac778",1.3);
  path(ctx,ring(.48),"#9cfac741");
  const halo=ctx.createRadialGradient(screen[0],screen[1],0,screen[0],screen[1],span);
  halo.addColorStop(0,"#afffc5ab");halo.addColorStop(.38,"#78e7aa5b");halo.addColorStop(1,"#64eaaa00");
  circle(ctx,screen,span,halo);circle(ctx,screen,3.3,"#d2ffdb");
  ctx.fillStyle="#d1ffe1";ctx.font="600 11px system-ui";ctx.fillText("PLUME CENTER", screen[0]+9,screen[1]-6);
}

function drawLinks(ctx, p, frame, sec) {
  const u=(sec%10)/10;
  for(const [a,b,delivered,newCount] of frame[3]){
    if(!delivered) continue;
    const x=frame[2][a],y=frame[2][b],a3=ocean(...x.slice(0,3)),b3=ocean(...y.slice(0,3));
    const curve=(v)=>{const q=mix(a3,b3,v);q[1]+=.22*Math.sin(Math.PI*v);return p(q);};
    const full=Array.from({length:14},(_,i)=>curve(i/13));
    path(ctx,full,newCount?"#d9ffdb99":"#77d9ef6b",newCount?1.7:1);
    circle(ctx,curve(u),newCount?4:2.8,newCount?"#d9ffdb":"#92eaff");
  }
}

function drawFleet(ctx,p,frames,index,t) {
  const frame=frames[index];
  for(let i=0;i<frame[2].length;i++){
    const record=frame[2][i], color=colors[Number(i>=3)], location=p(gliderPosition(frames,t,i));
    const trail=[];
    for(let j=Math.max(0,index-32);j<=index;j+=2) trail.push(p(ocean(...frames[j][2][i].slice(0,3))));
    path(ctx,trail,color+"79",1.4);
    if(record[3]!==null){
      const estimate=p(ocean(record[3],record[4],85));
      path(ctx,[location,estimate],color+"44",1,[3,5]);circle(ctx,estimate,5.3,color+"aa",true);
    }
    if (location[2] < near) continue;
    ctx.save();ctx.translate(location[0],location[1]);
    const old=frames[Math.max(0,index-1)][2][i], oldPoint=p(ocean(...old.slice(0,3)));
    ctx.rotate(Math.atan2(location[1]-oldPoint[1],location[0]-oldPoint[0]));
    const scale=clamp(5.2/location[2],1,3.2);
    ctx.scale(scale,scale);
    ctx.fillStyle=color;ctx.strokeStyle="#092737";ctx.lineWidth=1;
    ctx.beginPath();ctx.moveTo(9,0);ctx.lineTo(-6,-3.8);ctx.lineTo(-2,0);ctx.lineTo(-6,3.8);ctx.closePath();
    ctx.fill();ctx.stroke();ctx.restore();
    ctx.fillStyle=color;ctx.font="600 11px system-ui";
    ctx.fillText((i<3?"W":"E")+String(i%3+1),location[0]+7*scale,location[1]-8*scale);
  }
}

function scores(scene, run, frame, name) {
  const present=frame[2].slice(0,3).filter(row=>row[3]!==null);
  const errors=present.map(v=>Math.hypot(v[3]-frame[0],v[4]-frame[1])).sort((a,b)=>a-b);
  const mid=errors.length>>1, median=errors.length===2 ? (errors[0]+errors[1])/2 : errors[mid];
  const error=median===undefined ? "—" : (median/1000).toFixed(2)+" km";
  const missing=(3-present.length)+"/3";
  const recovery=state.t < 2400 ? "—" : run.recovery_s===null ? "Not reached" :
    state.t < 2400+run.recovery_s ? "Waiting" : run.recovery_s===0 ? "Already there" : run.recovery_s+" s";
  const mobile = mobileScores[name];
  for (const [target, value] of [[scene.err,error],[scene.missing,missing],[scene.recovery,recovery],
                                  [mobile.error,error],[mobile.missing,missing],[mobile.recovery,recovery]]) {
    if(target.textContent!==value)target.textContent=value;
  }
  const delivered=frame[3].filter(row=>row[2]).length;
  const status=name==="partition"&&state.t>=300&&state.t<2400
    ? "Cross-group contact cut" : delivered ? delivered+" cross-group "+(delivered===1?"reception":"receptions") : "No cross-group reception this slot";
  if(scene.status.textContent!==status)scene.status.textContent=status;
}

function draw(name) {
  const s=scenes[name], run=recordings[name], width=s.canvas.clientWidth,height=s.canvas.clientHeight;
  const idx=Math.min(run.frames.length-1,Math.floor(state.t/10)), frame=run.frames[idx];
  scores(s,run,frame,name);
  if(!width||!height||!s.ctx)return;
  const ratio=Math.min(2,devicePixelRatio||1), w=Math.round(width*ratio), h=Math.round(height*ratio);
  if(s.canvas.width!==w||s.canvas.height!==h){s.canvas.width=w;s.canvas.height=h;}
  const p=projector(state.t,run.frames,width,height), ctx=s.ctx;
  ctx.setTransform(ratio,0,0,ratio,0,0);
  drawOcean(ctx,p,frame,width,height);drawLinks(ctx,p,frame,state.t);drawFleet(ctx,p,run.frames,idx,state.t);
}

function describe(t) {
  if(t<300) return "Before the split, the west gliders have the first plume. The east gliders can receive those readings.";
  if(t<1200) return "The fleet split cuts every cross-group link. In the scattered-loss run, some deliveries still get through.";
  if(t<2400) return "The plume moves east. Watch the pale estimate rings: the west group can still point to the old source.";
  if(t<2520) return "Contact returns. Watch for an arc carrying a new reading to the west group and see when its estimates catch up.";
  return "Both groups can share observations again. The scores count only estimates that exist and show the missing ones separately.";
}

function setTime(t) {
  state.t=clamp(t,0,3600);
  $("scrub").value=String(Math.round(state.t));
  $("clock-now").textContent=clock(state.t);
  $("caption").textContent=describe(state.t);
  if(recordings)modes.forEach(draw);
  notify();
}

function setPlaying(active) {
  state.playing=active;
  $("play").textContent=active?"Pause":"Play";
  $("play").setAttribute("aria-pressed",String(active));
  notify();
}

function changeCamera(mode) {
  state.camera=mode;
  $("camera").setAttribute("aria-pressed",String(mode==="guided"));
  $("overhead").setAttribute("aria-pressed",String(mode==="top"));
  setTime(state.t);
}

function selectRecording(name) {
  if (!modes.includes(name)) return;
  state.mobile = name;
  for(const candidate of modes){
    scenes[candidate].box.toggleAttribute("data-mobile-visible",candidate===name);
    $("show-"+candidate).setAttribute("aria-pressed",String(candidate===name));
  }
  setTime(state.t);
}

function togglePlaying() {
  if(state.t>=3600)setTime(0);
  setPlaying(!state.playing);
}

function seek(t) {
  setPlaying(false);
  setTime(t);
}

function bind() {
  $("play").onclick=togglePlaying;
  $("camera").onclick=()=>changeCamera("guided");
  $("overhead").onclick=()=>changeCamera(state.camera==="top"?"guided":"top");
  $("scrub").oninput=(e)=>seek(Number(e.target.value));
  for(const b of document.querySelectorAll("[data-time]")) b.onclick=()=>seek(Number(b.dataset.time));
  for(const name of modes){
    $("show-"+name).onclick=()=>selectRecording(name);
    let drag;
    const canvas=scenes[name].canvas;
    canvas.addEventListener("pointerdown",e=>{drag=[e.clientX,e.clientY];canvas.setPointerCapture(e.pointerId);});
    canvas.addEventListener("pointermove",e=>{
      if(!drag)return;
      const dx=e.clientX-drag[0],dy=e.clientY-drag[1];
      state.yaw-=dx*.008;state.pitch=clamp(state.pitch+dy*.005,.13,1.33);
      drag=[e.clientX,e.clientY];changeCamera("orbit");
    });
    for(const type of ["pointerup","pointercancel"]) canvas.addEventListener(type,()=>{drag=null;});
    new ResizeObserver(()=>setTime(state.t)).observe(canvas);
  }
  setTime(openingSecond());
  bindRendererClock(() => state.t);
}

function loop(ms) {
  if(previousTime!==undefined&&state.playing){
    setTime(state.t+Math.min(.08,(ms-previousTime)/1000)*(reducedMotion?60:100));
    if(state.t>=3600)setPlaying(false);
  }
  previousTime=ms;requestAnimationFrame(loop);
}

fetch("./reconnect-replay.json").then(response=>{
  if(!response.ok)throw new Error("replay HTTP "+response.status);
  return response.json();
}).then(value=>{
  if(!modes.every(mode=>Array.isArray(value[mode]?.frames)&&value[mode].frames.length===361))
    throw new Error("unexpected replay format");
  recordings=value;
  bind();
  window.shoalReplay = {
    snapshot: () => cached,
    subscribe: (listener) => { subscribers.add(listener); return () => subscribers.delete(listener); },
    seek, play: togglePlaying, camera: changeCamera, select: selectRecording,
  };
  window.dispatchEvent(new Event("shoal-replay-ready"));
  requestAnimationFrame(loop);
}).catch(()=>{
  $("error").hidden=false;
  for(const name of modes)scenes[name].status.textContent="Replay unavailable";
});
