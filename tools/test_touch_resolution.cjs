// Regression tests for adaptive rendering only. No touch input mapping changes.
const assert=require('node:assert/strict'), fs=require('node:fs'), vm=require('node:vm');
const {frameWindow,backingRatio,sampleScale,viewport}=require('../web/touch.js');

// A timestamp of zero is legitimate; count completed intervals exactly.
let r=frameWindow(null,0,11,1);assert.equal(r.window.start,0);
for(let t=10;t<=1800;t+=10) r=frameWindow(r.window,t,11,r.scale);
assert.equal(r.mean,10);assert.equal(r.scale,1);assert.equal(r.window.intervals,0);
r=frameWindow(r.window,1800,11,1);assert.equal(r.window.intervals,0);
r=frameWindow(r.window,1790,11,1);assert.equal(r.window.start,1790);
r=frameWindow(r.window,NaN,11,1);assert.equal(r.window,null);
console.log('PASS valid zero timestamp, exact interval mean, repeated/backward/invalid timestamp reset');

// One window must never mix two FPS targets, or a skipped low cap window.
r=frameWindow(null,100,11,1);r=frameWindow(r.window,200,11,1);
r=frameWindow(r.window,300,15,1);assert.equal(r.window.start,300);assert.equal(r.window.intervals,0);
r=frameWindow(r.window,400,76,1);assert.equal(r.window,null);
r=frameWindow(r.window,500,15,1);assert.equal(r.window.start,500);
console.log('PASS cap change and disabled low-cap sampling restart timing');

// The small actual implementation block is evaluated with a synthetic layout,
// retaining the real resize/trackFrame logic. Counts are callback counts, not FPS.
const full=fs.readFileSync(require.resolve('../web/touch.js'),'utf8');
const code=full.slice(full.indexOf('  let scale = 1, timing'),full.indexOf('  function enable()'));
assert(code.length>0);
function fixture(dpr=1){
 return vm.runInNewContext(`let enabled=true,mode=1,view,devicePixelRatio=initialDpr,innerWidth=844,innerHeight=390;
 let document={hidden:false,hasFocus:()=>focused};let focused=true;
 let stage={style:{},clientWidth:844,clientHeight:390};let canvas={style:{}};
 let resizeCalls=0,cancelCalls=0;let window={visualViewport:null,onresize(){resizeCalls++;}};
 function cancel(){cancelCalls++;}
 ${code}
 ({tick:trackFrame,resize:resizePad,reset:resetTiming,state:()=>({scale,timing,resizeCalls,cancelCalls,width:canvas.style.width}),
 hide:v=>document.hidden=v,focus:v=>focused=v,dpr:v=>devicePixelRatio=v,layout:(w,h)=>{stage.clientWidth=w;stage.clientHeight=h;},geometry:(w,h)=>{innerWidth=w;innerHeight=h;stage.clientWidth=w;stage.clientHeight=h;}});`,{viewport,sampleScale,frameWindow,backingRatio,initialDpr:dpr});
}
// Hidden or unfocused frames are ineligible even for a short suspension.
let a=fixture();a.resize();a.tick(100,11);a.tick(200,11);a.hide(true);a.tick(250,11);assert.equal(a.state().timing,null);
a.hide(false);a.tick(400,11);assert.equal(a.state().timing.start,400);a.focus(false);a.tick(500,11);assert.equal(a.state().timing,null);
a.focus(true);a.tick(600,11);assert.equal(a.state().timing.start,600);
// Explicit lifecycle reset also protects visibility transitions without ticks.
a.reset();a.tick(650,11);assert.equal(a.state().timing.start,650);
console.log('PASS short hidden/focus loss and no-frame lifecycle restart');

// Same CSS geometry with different DPR must update backing ratio, without
// cancelling the held pointers. A real geometry resize retains cancellation.
a=fixture(1);a.resize();assert.equal(a.state().width,'100%');assert.equal(a.state().resizeCalls,1);assert.equal(a.state().cancelCalls,1);
a.dpr(2);a.resize();assert(parseFloat(a.state().width)>100);assert.equal(a.state().resizeCalls,2);assert.equal(a.state().cancelCalls,1);
a.resize();assert.equal(a.state().resizeCalls,2);
a.geometry(800,360);a.resize();assert.equal(a.state().resizeCalls,3);assert.equal(a.state().cancelCalls,2);
console.log('PASS same-size DPR refresh keeps touch ownership; real geometry change still cancels');

// At one CSS pixel per sample, adaptive changes cannot alter effective ratio.
a=fixture(1);a.resize();for(let t=100;t<=2000;t+=100)a.tick(t,11);
assert(a.state().scale<1);assert.equal(a.state().width,'100%');assert.equal(a.state().resizeCalls,1);
// Invalid layout and DPR never resize buffers or write invalid styles; valid layout retries.
a.layout(0,0);a.dpr(2);a.resize();assert.equal(a.state().resizeCalls,1);assert.equal(a.state().width,'100%');
a.layout(844,390);a.resize();assert.equal(a.state().resizeCalls,2);assert(parseFloat(a.state().width)>100);
assert.equal(backingRatio(0,390,2,1),null);assert.equal(backingRatio(844,390,NaN,1),null);assert.equal(backingRatio(844,390,1,.7),1);
assert.equal(sampleScale(1,38,11),.85);assert.equal(sampleScale(.7,48,11),.7);assert.equal(sampleScale(1,16.7,11),1);
console.log('PASS no redundant backing resize at floor, invalid layout guard and retry; unchanged quality limits');
