// Contract test for the browser adapter. No browser, WebGL or live pointer required.
const { readFileSync } = require('node:fs');
const assert = require('node:assert/strict');
const vm = require('node:vm');
require('./test_webgl_buffers.cjs');
const {position, viewport, movement, raceSteering, raidState, resultState, sampleScale} = require('../web/touch.js');
assert.equal(raceSteering(4,40).axis,0);
assert.equal(raceSteering(-140,40).axis,-1000);
assert.equal(raceSteering(240,40).x,40);
assert(raceSteering(18,40).axis > 0 && raceSteering(18,40).axis < 450);
for (let x=0;x<=55;x++) {
  assert.equal(raceSteering(x,40).axis + raceSteering(-x,40).axis, 0);
  assert(raceSteering(x+1,40).axis >= raceSteering(x,40).axis);
}
const rect = {top:8, left:12, right:402};
assert.deepEqual(position(72,108,rect,false), {x:60,y:100});
assert.deepEqual(position(302,68,rect,true), {x:60,y:100});
assert.deepEqual(position(402,8,rect,true), {x:0,y:0});
assert.deepEqual(position(12,852,rect,true), {x:844,y:390});
const zoom = viewport({scale:5,width:78,height:168.8,offsetLeft:36,offsetTop:95},390,844);
assert.deepEqual(zoom,{scale:5,rotated:true,width:844,height:390,x:114,y:95});
assert.deepEqual(position(100,115,{top:95,right:114},true,zoom.scale),{x:100,y:70});
assert.equal(viewport(null,844,390).rotated,false);
assert.deepEqual(movement(0,0,40).keys, []);
assert.deepEqual(movement(4,-5,40).keys, []);
assert.deepEqual(movement(-22,0,40).keys, ['KeyA']);
assert.deepEqual(movement(24,24,40).keys, ['KeyS','KeyD']);
assert.deepEqual(movement(0,-120,40), {keys:['KeyW','ShiftLeft'],x:0,y:-40});
console.log('Passed: landscape rotation, touch alignment, dead zone, diagonal and sprint');
assert.deepEqual(raidState(64 | 128 | (1 << 10) | (27 << 14) | (60 << 22)), {
  kind:1, loaded:27, reserve:60, ads:true, ended:false, loading:false, intro:false
});
assert.equal(raidState(64 | 512 | (1 << 30)).loading, true);
assert.equal(raidState(64 | 256).ended, true);
for (const flags of [-5,-3,-1,0,32,64,64|512]) assert.equal(resultState(flags), null);
for (const raid of [false,true]) for (const ready of [false,true]) {
  assert.deepEqual(resultState(256 | (raid ? 64 : 0) | (ready ? 0 : 512)), {raid, ready});
}
assert.equal(sampleScale(1,16.7,11),1);
assert.equal(sampleScale(1,38,11),.85);
assert.equal(sampleScale(.7,48,11),.7);
assert.equal(sampleScale(.8,13,11),.8500000000000001);
console.log('Passed: raid HUD fields and frame pressure thresholds');
class Bus {
  constructor(){ this.events = {}; }
  addEventListener(name,fn){
    const previous=this.events[name];
    this.events[name]=previous ? e=>{previous(e);fn(e);} : fn;
  }
  send(name,event={}){ this.events[name](event); }
}
const window=new Bus();
const wasm_memory={buffer:new Float32Array([0,0.25,-0.125]).buffer};
const hits=[];
const motors=[];
const vocals=[];
const param=()=>({setTargetAtTime(value){this.value=value;}});
window.AudioContext=class {
  currentTime=0;
  state='running';
  createBuffer(channels,count,rate){
    assert.equal(channels,1);
    assert.equal(rate,24000);
    return {copyToChannel(samples,channel){
      assert.equal(channel,0);
      assert.equal(samples.length,count);
      this.data=Array.from(samples);
    }};
  }
  createGain(){return {connect(){},disconnect(){},gain:param()};}
  createBufferSource(){return {
    playbackRate:param(),connect(node){this.node=node;},
    start(when, offset){if(offset !== undefined){this.offset=offset;vocals.push(this);}else if(this.loop) motors.push(this); else hits.push(this.buffer.data);},
    stop(){this.stopped=true;}
  };}
};
const data=new Map();
window.localStorage={getItem:key=>data.get(key)??null,setItem:(key,v)=>data.set(key,v)};
const document=new Bus();
const canvas=Object.assign(new Bus(), {focus(){},style:{},dataset:{},setAttribute(k,v){this[k]=v;},removeAttribute(k){delete this[k];}});
const message=new Bus();
const reader=Object.assign(new Bus(),{hidden:true,style:{},dataset:{}});
reader.querySelector=()=>reader;
const saveWarning={hidden:true,textContent:''};
const counter={}, trace={setAttribute(name,value){this.points=value;}};
let meterReset;
const listen=window.addEventListener.bind(window);
window.addEventListener=(name,fn)=>{if(name==='pagehide'&&!meterReset)meterReset=fn;listen(name,fn);};
const meter={hidden:true,toggleAttribute(){},querySelector:s=>s==='b'?counter:trace};
document.querySelector=s=>s==='#fps'?meter:null;
const music=Object.assign(new Bus(),{paused:true,volume:1,currentTime:0,plays:0,load(){},play(){this.paused=false;this.plays++;this.send('playing');},pause(){this.paused=true;this.send('pause');}});
const env={};
document.hasFocus=()=>true;
document.getElementById=id=>id==='glcanvas'?canvas:id==='song'?music:id==='notices'?reader:id==='record-warning'?saveWarning:message;
document.exitPointerLock=()=>{document.pointerLockElement=null;document.send('pointerlockchange');};
const grant=()=>{document.pointerLockElement=canvas; document.send('pointerlockchange');};
const deny=()=>document.send('pointerlockerror');
canvas.requestPointerLock=grant;
vm.runInNewContext(readFileSync(require.resolve('../web/controls.js'),'utf8'),{
  window,document,wasm_memory,TextEncoder,TextDecoder,location:{protocol:'http:'},load(){},setTimeout(){},
  miniquad_add_plugin:plugin=>plugin.register_plugin({env}),
});
for (const fps of [91,78,67,13]) {
  env.nanhu_fps(fps);
  for (const refresh of [60,144]) {
    env.nanhu_fps(fps);
    let frames = 0;
    for (let i=0; i<refresh*10; i++) {
      if (window.nanhuFrameDue(i*1000/refresh)) frames++;
    }
    assert.equal(frames, 10*Math.min(refresh,fps));
    assert.equal(window.nanhuFrameDue(50000),true);
    assert.equal(window.nanhuFrameDue(50001),false);
  }
}
// Drive the actual frame callback with a virtual RAF clock. Rendering at
// 13 FPS on a high refresh display must never show the browser's 144 Hz.
const animation=readFileSync(require.resolve('../web/mq_js_bundle.js'),'utf8')
  .match(/function animation\(t\)\{[^}]*\}/)[0];
let time=0, completed=0;
const animate=vm.runInNewContext('('+animation+')',{
  window,performance:{now:()=>time},wasm_exports:{frame(){completed++;}},
});
window.blocking_event_loop=true;
env.nanhu_mode(5);
for(const fps of [91,78,67,13]){
  for(const refresh of [60,144]){
    // The mock event bus has a single handler slot per event.
    meterReset();
    assert(meter.hidden);
    completed=0;
    env.nanhu_fps(fps);
    for(let i=0;i<refresh*10;i++)animate(time=i*1000/refresh);
    assert.equal(completed,10*Math.min(refresh,fps));
    assert.equal(Number(counter.textContent), Math.min(refresh,fps));
    assert(!meter.hidden&&trace.points.split(' ').length===12);
  }
}
// A 500 ms measurement with an exact frame count and a variable end time.
function sampleRate(fps, start=0) {
  const n=Math.ceil(fps/2);
  for(let i=0;i<=n;i++) window.nanhuFrameDrawn(start+i*1000/fps);
  return Number(counter.textContent);
}
for(const cap of [91,78,67,13]){
  env.nanhu_fps(cap);
  for(let offset=-3;offset<=3;offset++){
    meterReset();
    assert.equal(sampleRate(cap+offset),Math.abs(offset)<=2?cap:cap+offset);
  }
}
meterReset();
env.nanhu_fps(91);
assert.equal(sampleRate(77),77); // Never snap to another preset.
env.nanhu_fps(78);
window.nanhuFrameDrawn(1000);
assert(meter.hidden); // A new cap starts a fresh window.
for(let i=1;i<=38;i++) window.nanhuFrameDrawn(1000+i*1000/76);
assert.equal(Number(counter.textContent),78);
for(let i=1;i<=40;i++) window.nanhuFrameDrawn(1500+i*1000/80);
assert.equal(Number(counter.textContent),78);
assert.equal(trace.points,'1.0,2.7 32.0,2.0'); // Graph still shows 76 then 80.
console.log('Passed: completed callbacks, FPS cap labels, reset and measured history');
const sample=()=>[env.nanhu_dx(),env.nanhu_dy()];
const click=(x=0,y=0)=>canvas.send('mousedown',{button:0,clientX:x,clientY:y});
const move=(x,y,buttons=0)=>window.send('mousemove',{clientX:x,clientY:y,movementX:x,movementY:y,buttons});
const key=code=>canvas.send('keydown',{code,preventDefault(){}});
env.nanhu_mode(5);
assert.equal(canvas.dataset.mode, 'menu');
for(const [flags,page] of [[-1,'title'],[-2,'panel'],[-5,'panel'],[-6,'workshop'],[-3,'workshop'],[-4,'workshop'],[-15,'fitting'],[-3,'fitting'],[-1,'title']]) {
  env.nanhu_touch(flags);
  assert.equal(canvas.dataset.menuPage,page);
}
const destinations=[];
window.open=(...args)=>destinations.push(args);
env.nanhu_open_about(0);
env.nanhu_touch(-7);
assert.equal(canvas.dataset.menuPage,'about');
assert.match(canvas['aria-description'],/流年酱.*Blueberry.*陈.*（武理飞车 创始人）.*3510858636/);
env.nanhu_open_about(0);
env.nanhu_open_about(1);
env.nanhu_open_about(2);
env.nanhu_touch(-1);
assert.equal(canvas['aria-description'],undefined);
env.nanhu_open_about(1);
assert.deepEqual(destinations,[
  ['https://github.com/Liunian520','_blank','noopener,noreferrer'],
  ['https://github.com/Liunian520/wuli-life-nanhu','_blank','noopener,noreferrer']
]);
delete window.open;
click(60,220);
key('Enter');
assert.equal(env.nanhu_status(),0);
assert.equal(music.plays,0);
env.nanhu_mode(0);
assert.equal(typeof env.nanhu_record,'function');
assert.equal(env.nanhu_record(0),0);
assert.equal(env.nanhu_store(12,3417,6510),1);
assert.deepEqual([0,1,2].map(i=>env.nanhu_record(i)),[12,3417,6510]);
assert.equal(env.nanhu_sky_history(-1),0);
assert.equal(env.nanhu_sky_history(15383),1);
assert.equal(env.nanhu_sky_history(-1),15383);
for(const v of [0,4194305,NaN,1.25,"15"]) assert.equal(env.nanhu_sky_history(v),0);
data.set('nanhu.sky.v1','bad');
assert.equal(env.nanhu_sky_history(-1),0);
const skyStore = window.localStorage;
window.localStorage = {getItem(){throw Error("blocked")},setItem(){throw Error("blocked")}};
assert.equal(env.nanhu_sky_history(-1),0);
assert.equal(env.nanhu_sky_history(123),0);
window.localStorage = skyStore;
data.delete('nanhu.sky.v1');
// The device outfit has a separate slot. Corrupt reads and denied writes
// must not overwrite game settings.
assert.equal(env.nanhu_look(-1),0);
assert.equal(env.nanhu_look(0x40000003),1);
assert.equal(env.nanhu_look(-1),0x40000003);
assert.equal(env.nanhu_look(0),0);
assert.equal(env.nanhu_look(0x80000000),0);
assert.equal(env.nanhu_look(-1),0x40000003);
data.set('nanhu.look.v1','1234x');
assert.equal(env.nanhu_look(-1),0);
data.delete('nanhu.look.v1');
assert.equal(env.nanhu_preferences(-1),0);
assert.equal(env.nanhu_preferences(328),1);
assert.equal(env.nanhu_preferences(-1),328);
// Invalid settings must never become a successful write or advance the baseline.
for(const value of [null,true,{},[360],'360',NaN,Infinity,0,360.5,65537,4294967656]){
  assert.equal(env.nanhu_preferences(value),0);
  assert.equal(data.get('nanhu.settings.v1'),'328');
  assert.equal(saveWarning.hidden,false);
  assert.match(saveWarning.textContent,/格式无效/);
}
const put=window.localStorage.setItem;
window.localStorage.setItem=()=>{throw new Error('denied');};
assert.equal(env.nanhu_look(0x40000003),0);
assert.equal(env.nanhu_look(-1),0);
assert.equal(env.nanhu_preferences(65864),0);
window.localStorage.setItem=put;
env.nanhu_storage_changes(2); // Settings retry still pending.
assert.equal(env.nanhu_store(12,3417,6510),1);
assert.equal(saveWarning.hidden,false);
assert.match(saveWarning.textContent,/设置.*未保存.*重试/);
assert.equal(data.get('nanhu.settings.v1'),'328');
env.nanhu_storage_changes(3); // The user reverted the unsaved edit.
assert.equal(saveWarning.hidden,true);
window.localStorage.setItem=()=>{throw new Error('quota');};
assert.equal(env.nanhu_store(8,3417,6510),0);
assert.equal(env.nanhu_preferences(65864),0);
assert.equal(env.nanhu_record(0),12);
assert.equal(env.nanhu_preferences(-1),328);
window.localStorage.setItem=put;
assert.equal(env.nanhu_store(8,3417,6510),1);
assert.equal(env.nanhu_preferences(65864),1);
// A stale tab with only badge 8 cannot remove the existing badge 4.
assert.equal(env.nanhu_record(0),12);
assert.equal(env.nanhu_preferences(-1),65864);
assert.equal(saveWarning.hidden,true);
data.set('nanhu.records.v1','{');
assert.equal(env.nanhu_record(0),0);
for (const [raw,expected] of [
  ['[1,null,9750]',[1,0,9750]], ['[64,6123,8640001]',[0,6123,0]],
  ['[63,8640000,1]',[63,8640000,1]], ['[2,-1,0.5]',[2,0,0]],
  ['[4,"5",true]',[4,0,0]], ['[1,2]',[0,0,0]], ['[1,2,3,4]',[0,0,0]]
]) {
  data.set('nanhu.records.v1',raw);
  assert.deepEqual([0,1,2].map(i=>env.nanhu_record(i)),expected,raw);
  assert.equal(data.get('nanhu.records.v1'),raw);
}
for (const raw of ['4295033160','328.9','-1','1e3','0x148','65537']) {
  data.set('nanhu.settings.v1',raw);
  assert.equal(env.nanhu_preferences(-1),0,raw);
}
const get=window.localStorage.getItem;
data.set('nanhu.records.v1','[1,6123,9750]');
data.set('nanhu.settings.v1','360');
window.localStorage.getItem=()=>{throw new Error('read denied');};
assert.equal(env.nanhu_record(0),0);
assert.equal(env.nanhu_preferences(-1),0);
assert.equal(env.nanhu_store(8,0,8000),0);
assert.equal(env.nanhu_preferences(328),0);
window.localStorage.getItem=get;
assert.equal(env.nanhu_store(8,0,8000),1);
assert.equal(env.nanhu_store(10,7000,8000),1);
assert.equal(data.get('nanhu.records.v1'),'[11,6123,8000]');
assert.equal(env.nanhu_preferences(328),1);
assert.equal(data.get('nanhu.settings.v1'),'360');
assert.equal(env.nanhu_preferences(330),1);
assert.equal(data.get('nanhu.settings.v1'),'362');
console.log('Passed: independent record fields, old settings, blocked reads and subsequent saves');
// Checkpoint writes compare the loaded bytes, even when another tab has
// already cleared a run. Quota errors are retryable; a stale slot is not.
{
  const memory = wasm_memory.buffer, previous = window.localStorage;
  wasm_memory.buffer = new ArrayBuffer(128);
  const bytes = new Uint8Array(wasm_memory.buffer);
  const saved = new Map();
  window.localStorage = {
    getItem: k => saved.get(k) ?? null,
    setItem: (k,v) => saved.set(k,v)
  };
  assert.equal(env.nanhu_guard_load(0,0),0);
  bytes.set(new TextEncoder().encode('abcxyz'));
  assert.equal(env.nanhu_guard_save(0,0,0,3),1);
  assert.equal(env.nanhu_guard_load(0,0),3);
  assert.equal(env.nanhu_guard_load(8,2),-1);
  assert.equal(env.nanhu_guard_load(8,3),3);
  assert.equal(env.nanhu_guard_save(8,3,3,3),1);
  assert.equal(env.nanhu_guard_save(8,3,0,3),-1);
  assert.equal(saved.get('nanhu.defense.v1'),'xyz');
  const bankKey = 'nanhu.extraction.v3';
  saved.set(bankKey, 'other tab');
  assert.equal(env.nanhu_guard_save(3,3,0,3,0,3),-1);
  assert.equal(saved.get('nanhu.defense.v1'),'xyz');
  saved.delete(bankKey);
  window.localStorage.setItem = (key,v) => {
    if (key === bankKey) throw new Error('quota');
    saved.set(key,v);
  };
  assert.equal(env.nanhu_guard_save(3,3,0,3,0,3),0);
  assert.equal(saved.get('nanhu.defense.v1'),'xyz');
  window.localStorage.setItem = (k,v) => saved.set(k,v);
  assert.equal(env.nanhu_guard_save(3,3,0,3,3,3),1);
  assert.equal(saved.get(bankKey),'xyz');
  assert.equal(saved.get('nanhu.defense.v1'),'abc');
  window.localStorage.setItem = () => { throw new Error('quota'); };
  assert.equal(env.nanhu_guard_save(0,3,3,3),0);
  assert.equal(saved.get('nanhu.defense.v1'),'abc');
  window.localStorage = previous;
  wasm_memory.buffer = memory;
}
Object.defineProperty(window,'localStorage',{get(){throw new Error("disabled");}});
assert.equal(env.nanhu_store(1,2,3),0);
assert.equal(env.nanhu_preferences(328),0);
assert.equal(env.nanhu_record(1),0);
assert.equal(env.nanhu_music(0, 0),0);
assert.equal(music.src,undefined);
assert.equal(env.nanhu_music(0, 1),1);
assert.equal(music.src,'./bgm_nanhu.mp3');
assert.equal(env.nanhu_music(0, 1, 1),1);
assert.equal(music.src,'./zhuoyue.mp3');
assert.equal(music.plays,0);
env.nanhu_mode(5);
env.nanhu_resume();
assert.equal(music.volume,0);
assert.equal(music.paused,false);
assert.match(canvas['aria-label'],/播放中/);
assert.equal(env.nanhu_status(),1);
env.nanhu_mode(1);
env.nanhu_thump(4,2,24000);
assert.deepEqual(hits,[[0.25,-0.125]]);
env.nanhu_motor(4,2,24000,0.05,0.6);
env.nanhu_motor(4,2,24000,0.08,1.2);
assert.equal(motors.length,1);
assert.equal(motors[0].playbackRate.value,1.2);
assert.equal(motors[0].node.gain.value,0.08);
env.nanhu_wind(4,2,24000,0.03);
env.nanhu_wind(4,2,24000,0.05);
assert.equal(motors.length,2);
assert.equal(motors[1].node.gain.value,0.05);
assert.equal(motors[0].node.gain.value,0.08);
// A late listener hears the current verse. Ordinary attenuation changes
// only adjust gain, while seeking and pausing never leave overlapping audio.
env.nanhu_vocal(4,2,24000,0.12,4.2);
env.nanhu_vocal(4,2,24000,0.07,4.25);
assert.equal(vocals.length,1);
assert.equal(vocals[0].offset,4.2);
assert.equal(vocals[0].node.gain.value,0.07);
env.nanhu_vocal(4,2,24000,0.08,8.6);
assert.equal(vocals.length,2);
assert.ok(vocals[0].stopped);
env.nanhu_vocal(4,2,24000,0,0);
assert.ok(vocals[1].stopped);
env.nanhu_vocal(4,2,24000,0.09,10.8);
assert.equal(env.nanhu_music(0.08),1);
assert.equal(music.volume,0.08);
music.currentTime=17;
for (const code of ['KeyI','KeyJ','KeyN','KeyK','KeyP','BracketRight','BracketLeft','KeyL','KeyG','Digit1','Digit7','Digit8','KeyF','KeyX','KeyC','KeyZ','Space','Enter','NumpadEnter','Tab','KeyU','KeyR','Home','Numpad1','Numpad3','Numpad7','Numpad9','F1','F2','F3','F4','F5','F6']) {
  let taken=false;
  canvas.send('keydown',{code,preventDefault(){taken=true;}});
  assert.equal(taken,true,code);
}
move(325,-20); move(900,0);
assert.deepEqual(sample(),[325,-20]);
key('KeyU'); assert.equal(env.nanhu_status(),1);
move(11,-3); move(8,7); move(1400,400);
assert.deepEqual(sample(),[19,4]);
assert.deepEqual(sample(),[0,0]);
move(8,9);
env.nanhu_mode(2);
assert.ok(vocals[2].stopped);
assert.equal(motors[0].stopped,true);
assert.equal(motors[1].stopped,true);
env.nanhu_wind(4,2,24000,0.03);
assert.equal(motors.length,2);
env.nanhu_thump(4,2,24000);
assert.equal(hits.length,1);
env.nanhu_music(0.04);
assert.equal(music.plays,1);
assert.equal(music.volume,0.04);
assert.equal(music.currentTime,17);
assert.deepEqual(sample(),[0,0]);
assert.equal(env.nanhu_status(),0);
key('KeyM'); env.nanhu_mode(1);
assert.equal(env.nanhu_status(),1);
for (const code of ['KeyL','Digit6','KeyU','KeyZ']) {
  env.nanhu_mode(code === 'KeyL' ? 3 : 2);
  key(code); env.nanhu_mode(1);
  assert.equal(env.nanhu_status(),1,code);
}
// Neither card selection nor building shortcuts are map exits. Pausing
// and resuming the board should keep the cursor available as well.
env.nanhu_mode(7);
assert.equal(canvas.dataset.mode,'planning');
for (const code of ['Enter','Digit1','Digit2','Digit3','Digit4','Digit5','Digit6','KeyM','KeyR']) {
  key(code);
  assert.equal(env.nanhu_status(),0,code);
}
env.nanhu_mode(5); env.nanhu_mode(7);
assert.equal(env.nanhu_status(),0);
env.nanhu_mode(1);
assert.equal(env.nanhu_status(),1);
env.nanhu_mode(4);
assert.equal(canvas.dataset.mode,'journal');
env.nanhu_workshop_guide(1);
for (const code of ['Backspace','Enter','F2']) {
  key(code);
  assert.equal(env.nanhu_status(),0,'keep the guide unlocked');
}
env.nanhu_workshop_guide(0);
key('Enter');env.nanhu_mode(1);
assert.equal(env.nanhu_status(),1);
// A key arriving on the result screen must not silently opt into dragging.
env.nanhu_event(1);
move(74,-13);
key('KeyV');
env.nanhu_event(0);
assert.equal(env.nanhu_status(),1,'keep capture across death');
assert.deepEqual(sample(),[0,0]);
move(19,-5);assert.deepEqual(sample(),[19,-5]);
for (const restart of ['Enter','KeyR',null]) {
  env.nanhu_mode(0);
  canvas.requestPointerLock=deny; click(); env.nanhu_mode(1);
  assert.equal(env.nanhu_status(),2);
  env.nanhu_event(1);
  canvas.requestPointerLock=grant;
  if (restart) key(restart);
  env.nanhu_event(0);
  assert.equal(env.nanhu_status(),1,'restore on '+(restart || 'countdown'));
  move(12,7);assert.deepEqual(sample(),[12,7]);
}
env.nanhu_mode(0);
canvas.requestPointerLock=deny;click();env.nanhu_mode(1);
env.nanhu_event(1);env.nanhu_event(0);
assert.equal(env.nanhu_status(),2,'denied automatic capture keeps drag available');
canvas.requestPointerLock=grant;
key('KeyW');
assert.equal(env.nanhu_status(),1,'retry on the first movement gesture');
move(-17,9);assert.deepEqual(sample(),[-17,9]);
key('KeyV');
assert.equal(env.nanhu_status(),2);
env.nanhu_mode(7);
assert.equal(env.nanhu_status(),0);
env.nanhu_mode(1);
assert.equal(env.nanhu_status(),2,'retain drag preference when leaving construction');
env.nanhu_event(1);
assert.equal(message.textContent,'');
env.nanhu_event(0);
assert.ok(message.textContent);
env.nanhu_touch(64 | 256);
env.nanhu_touch(-3);
assert.equal(message.textContent,'');
env.nanhu_touch(64);
assert.ok(message.textContent);
move(50,200); assert.deepEqual(sample(),[0,0]);
click(840,650); move(854,640,1); window.send('mouseup',{button:0});
move(100,200);
assert.deepEqual(sample(),[14,-10]);
key('KeyV'); assert.equal(env.nanhu_status(),1);
env.nanhu_motor(4,2,24000,0.08,1.2);
env.nanhu_wind(4,2,24000,0.03);
env.nanhu_wind(4,2,24000,0);
assert.equal(motors[3].stopped,true);
assert(!motors[2].stopped);
env.nanhu_wind(4,2,24000,0.03);
window.send('blur'); assert.equal(env.nanhu_status(),0);
assert.equal(motors[2].stopped,true);
assert.equal(motors[4].stopped,true);
assert.equal(music.paused,true);
assert.match(canvas['aria-label'],/已暂停/);
assert.equal(music.volume,0);
env.nanhu_mode(0);
canvas.requestPointerLock=deny;click();env.nanhu_mode(1);
assert.equal(env.nanhu_status(),2);
click(5,10); move(9,32,1); window.send('resize');
assert.deepEqual(sample(),[0,0]);
// Keep the left-button gesture, but never turn from pre-resize coordinates.
move(490,310,1);
assert.deepEqual(sample(),[0,0]);
window.send('mouseup',{button:2});
move(610,300,1);
assert.deepEqual(sample(),[120,-10]);
window.send('resize');
window.send('mouseup',{button:0});
assert.equal(canvas.style.cursor,'grab');
move(100,130,1);
assert.deepEqual(sample(),[0,0]);
click(20,10); move(28,15,1);
assert.deepEqual(sample(),[8,5]);
move(50,30,0); move(65,50,1);
assert.equal(canvas.style.cursor,'grab');
assert.deepEqual(sample(),[0,0]);
document.hidden=true;document.send('visibilitychange');
env.nanhu_music(0.08);
assert.equal(music.paused,true);
assert.equal(music.currentTime,17);
assert.equal(env.nanhu_status(),-1);
document.hidden=false;
assert.equal(env.nanhu_status(),0);
console.log('Passed: capture, drain, spikes, map, toggle, drag, release, focus, denied lock, resize, visibility, ride keys, event reset and music');
