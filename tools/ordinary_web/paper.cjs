// Actual ordinary map and photo UI; this may run against same archived WASM
// with changed JS only, or a full same-commit WASM. No recorded audio served.
const assert=require('node:assert/strict');
const {fixture}=require('./fixture.cjs');
const {server,route,launch,check,stats,installOrdinaryWitness,requireOrdinary}=fixture('paper');
function instrument(){
 const rows=new WeakMap(),start=AudioBufferSourceNode.prototype.start,stop=AudioBufferSourceNode.prototype.stop,disconnect=AudioNode.prototype.disconnect;
 window.audioQA={rows:[],tag:null,blurNext:false,silenceCalls:[]};
 const instantiate=WebAssembly.instantiate;
 WebAssembly.instantiate=function(mod,imports){
  const fn=imports.env.nanhu_map_silence;
  if(fn)imports.env.nanhu_map_silence=(...args)=>{audioQA.silenceCalls.push({tag:audioQA.tag,at:performance.now()});return fn(...args);};
  return instantiate.apply(this,arguments);
 };
 AudioBufferSourceNode.prototype.start=function(...args){
  const ret=start.apply(this,args),b=this.buffer;
  if(!this.loop&&b&&b.sampleRate===24000&&[2400,3360].includes(b.length)){
   const d=b.getChannelData(0);let peak=0,first=-1,last=-1;
   for(let i=0;i<d.length;i++){if(d[i]!==0){if(first<0)first=i;last=i;}peak=Math.max(peak,Math.abs(d[i]));}
   const photo=b.length===2400&&first===24&&last===1655;
   const row={tag:audioQA.tag,kind:photo?'photo':b.length===3360?'paper-open':'paper-close',count:b.length,peak,first,last,mode:document.querySelector('#glcanvas')?.dataset.mode,started:performance.now(),ended:null,stops:0,disconnects:0};
   rows.set(this,row);audioQA.rows.push(row);this.addEventListener('ended',()=>row.ended=performance.now());
   if(audioQA.blurNext&&row.kind==='paper-open'){audioQA.blurNext=false;queueMicrotask(()=>window.dispatchEvent(new Event('blur')));}
  }
  return ret;
 };
 AudioBufferSourceNode.prototype.stop=function(...args){const row=rows.get(this);if(row)row.stops++;return stop.apply(this,args);};
 AudioNode.prototype.disconnect=function(...args){const row=rows.get(this);if(row)row.disconnects++;return disconnect.apply(this,args);};
}
async function run(browser,origin,touch){
 const width=touch?844:1280,height=touch?390:720;const ctx=await browser.newContext({viewport:{width,height},hasTouch:touch,isMobile:touch,serviceWorkers:'block'});
 await route(ctx,origin);
 const p=await ctx.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));p.setDefaultTimeout(25000);await installOrdinaryWitness(p);await p.addInitScript(instrument);
 const wait=ms=>p.waitForTimeout(ms),mode=m=>p.waitForSelector('#glcanvas[data-mode="'+m+'"]');
 const clickMenu=async(y)=>{const scale=Math.min(width/720,height/720),x=Math.min(width*.076,128*scale)+96*scale;if(touch)await p.touchscreen.tap(x,y*scale);else await p.mouse.click(x,y*scale);await wait(250);};
 const tap=async s=>{let b=await p.locator(s).boundingBox();assert(b&&b.width>0,s);await p.touchscreen.tap(b.x+b.width/2,b.y+b.height/2);await wait(80);};
 const key=async k=>{await p.keyboard.press(k,{delay:35});await wait(80);};
 const mapOpen=()=>touch?tap('#play .map-button[data-code="KeyM"]'):key('m'), mapClose=()=>touch?tap('#panels [data-code="Escape"]'):key('m');
 const extra=async c=>{await tap('#more');await tap('#extras [data-code="'+c+'"]');};
 const tag=async(t)=>p.evaluate(t=>audioQA.tag=t,t);
 const row=async(t)=>{await p.waitForFunction(t=>audioQA.rows.some(x=>x.tag===t&&x.ended!==null),t,{timeout:3500});let rows=await p.evaluate(t=>audioQA.rows.filter(x=>x.tag===t),t);assert.equal(rows.length,1,JSON.stringify(rows));return rows[0];};
 try{
  await p.goto(origin);await p.waitForSelector('#glcanvas[data-menu-page=title]');for(const y of[309,245,601])await clickMenu(y);await mode('playing');await requireOrdinary(p);await wait(350);
  await tag('open-normal');await mapOpen();await mode('map');const open=await row('open-normal');
  await tag('close-normal');await mapClose();await mode('playing');const close=await row('close-normal');
  assert.equal(open.kind,'paper-open');assert.equal(close.kind,'paper-close');assert.equal(open.stops,0);assert.equal(close.stops,0);
  await tag('open-synthetic-blur');await p.evaluate(()=>audioQA.blurNext=true);await mapOpen();await mode('map');const blur=await row('open-synthetic-blur');
  await tag('close-after-blur');await mapClose();await mode('playing');await row('close-after-blur');
  await tag('photo-normal');if(touch)await extra('KeyK');else await key('k');await wait(1350);if(touch)await tap('#action');else await key('g');
  const photo=await row('photo-normal');assert.equal(photo.kind,'photo');assert.equal(photo.stops,0);
  // Full same-generation WASM: exercise real visible input while a paper
  // source is active. No synthetic game transitions or gameplay state.
  const startRow=async t=>{await p.waitForFunction(t=>audioQA.rows.some(x=>x.tag===t),t,{timeout:3500});};
  const tapFast=async s=>{let b=await p.locator(s).boundingBox();assert(b&&b.width>0,s);await p.touchscreen.tap(b.x+b.width/2,b.y+b.height/2);};
  const fastOpen=()=>touch?tapFast('#play .map-button[data-code="KeyM"]'):p.keyboard.press('m');
  const fastClose=()=>touch?tapFast('#panels [data-code="Escape"]'):p.keyboard.press('m');
  let muteResult=null;
  // Leave photo observation using the same ordinary map button.
  if(!touch){
    await tag('active-open-mute');await fastOpen();await startRow('active-open-mute');
    await p.keyboard.press('p');const muted=await row('active-open-mute');
    assert.equal(muted.stops,1,'active paper did not stop on keyboard mute');
    assert.equal(muted.disconnects,1);
    await tag('muted-close');await fastClose();await mode('playing');await wait(250);
    assert.equal(await p.evaluate(()=>audioQA.rows.filter(x=>x.tag==='muted-close').length),0,'muted map replay');
    await p.keyboard.press('p');await wait(250);
    assert.equal(await p.evaluate(()=>audioQA.rows.filter(x=>x.tag==='muted-close').length),0,'unmute replay');
    muteResult=muted;
  }
  await tag('open-before-active-pause');await fastOpen();await mode('map');await row('open-before-active-pause');
  await tag('active-close-pause');await fastClose();await startRow('active-close-pause');await mode('playing');
  if(touch)await tapFast('#play [data-code="Escape"]');else await p.keyboard.press('Escape');
  await mode('menu');const pausedSource=await row('active-close-pause');
  const silenceCalls=await p.evaluate(()=>audioQA.silenceCalls);
  assert(silenceCalls.some(x=>x.tag==='active-close-pause'),'Rust map_silence did not run on pause');
  if(!touch)assert(silenceCalls.some(x=>x.tag==='active-open-mute'),'Rust map_silence did not run on mute');
  // The 100ms close paper may naturally end before automation's actual UI
  // pause on a slow frame; successful import proves cancellation was attempted.
  assert.equal(pausedSource.disconnects,1);
  await clickMenu(330);await mode('playing');await wait(250);
  assert.equal(await p.evaluate(()=>audioQA.rows.filter(x=>x.tag==='active-close-pause').length),1,'resume replay');
  const result={touch,actualOrdinaryMapAndPhoto:true,syntheticBlurNotGenuine:true,open,close,blur,photo,muteResult,pausedSource,silenceCalls,mediaRequests:stats.media,errors,allRows:await p.evaluate(()=>audioQA.rows)};
  assert.deepEqual(errors,[]);assert.equal(stats.media,0);
    {
      assert.equal(open.disconnects,1);assert.equal(close.disconnects,1);
      assert.equal(blur.stops,1);assert.equal(blur.disconnects,1);
      assert.equal(photo.disconnects,1);
    }
  console.log('DETAIL',JSON.stringify(result));console.log('PASS',JSON.stringify({touch,openDisconnect:open.disconnects,closeDisconnect:close.disconnects,paperBlurStops:blur.stops,paperBlurDisconnect:blur.disconnects,photoDisconnect:photo.disconnects,muteStops:muteResult?.stops??null,pauseStops:pausedSource.stops,silenceCallCount:silenceCalls.length,mediaRequests:stats.media,errors}));
 }finally{await ctx.close();}
}
(async()=>{await new Promise(r=>server.listen(0,'127.0.0.1',r));let b;try{const origin='http://127.0.0.1:'+server.address().port;b=await launch();await run(b,origin,false);await run(b,origin,true);check();}finally{if(b)await b.close();await new Promise(r=>server.close(r));}})().catch(e=>{console.error(e);process.exitCode=1;});
