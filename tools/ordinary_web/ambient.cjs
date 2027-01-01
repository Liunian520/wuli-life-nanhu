// Actual local built WASM: ordinary sightseeing UI only; no music fetched or played.
// Muted headless browser: inspect real WebAudio scheduling, not listening quality.
const assert=require('node:assert/strict');

const {fixture}=require('./fixture.cjs');
const {server,route,launch,check,stats}=fixture('ambient');
function observe(){
 const ids=new WeakMap(),nodes=new WeakMap();window.ambientQA=[];
 const connect=AudioBufferSourceNode.prototype.connect, start=AudioBufferSourceNode.prototype.start, stop=AudioBufferSourceNode.prototype.stop;
 AudioBufferSourceNode.prototype.connect=function(node,...rest){nodes.set(this,node);return connect.call(this,node,...rest);};
 AudioBufferSourceNode.prototype.start=function(...args){
  const ret=start.apply(this,args), b=this.buffer;
  if(!this.loop && b && b.sampleRate===24000 && [16800,23040,26400,28800].includes(b.length)){
   const data=b.getChannelData(0);let peak=0;for(const v of data)peak=Math.max(peak,Math.abs(v));
   const row={samples:b.length,rate:b.sampleRate,peak,ends:[data[0],data[data.length-1]],gain:nodes.get(this)?.gain?.value,mode:document.getElementById('glcanvas')?.dataset.mode,started:performance.now(),stop:null,ended:null};
   window.ambientQA.push(row);ids.set(this,row);
   this.addEventListener('ended',()=>{row.ended=performance.now();});
  }
  return ret;
 };
 AudioBufferSourceNode.prototype.stop=function(...args){const row=ids.get(this);if(row)row.stop=performance.now();return stop.apply(this,args);};
}
async function run(browser,origin,touch,syntheticOnly=false){
 const width=touch?844:1280,height=touch?390:720;
 const ctx=await browser.newContext({viewport:{width,height},isMobile:touch,hasTouch:touch,serviceWorkers:'block'});

 await route(ctx,origin);
 const page=await ctx.newPage(); const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.addInitScript(observe);page.setDefaultTimeout(22000);
 const wait=(ms=230)=>page.waitForTimeout(ms);
 const mode=m=>page.waitForSelector('#glcanvas[data-mode="'+m+'"]');
 const report=()=>page.evaluate(()=>window.ambientQA);
 const menu=async y=>{const scale=Math.min(width/720,height/720);const x=Math.min(width*.076,128*scale)+96*scale;if(touch)await page.touchscreen.tap(x,y*scale);else await page.mouse.click(x,y*scale);await wait(260);};
 const tap=async selector=>{const b=await page.locator(selector).boundingBox();assert(b&&b.width>0,selector);await page.touchscreen.tap(b.x+b.width/2,b.y+b.height/2);await wait(70);};
 const key=async(code)=>{await page.keyboard.press(code,{delay:20});await wait(30);};
 const extras=async code=>{await tap('#more');await tap('#extras [data-code="'+code+'"]');};
 const muted=async()=>{if(touch)await extras('KeyP');else await key('p');};
 const pause=async()=>{if(touch)await tap('#play [data-code="Escape"]');else await key('Escape');};
 const next=async(before,kind=null)=>{
   await page.waitForFunction(({before,kind})=>window.ambientQA.slice(before).some(x=>!kind||x.samples===kind),{before,kind},{timeout:9000});
   const q=await report(); const idx=q.findIndex((r,i)=>i>=before&&(!kind||r.samples===kind));return [idx,q[idx]];
 };
 const fresh=async()=>next((await report()).length);
 const checkStopped=async(idx,label)=>{
   await page.waitForFunction(i=>window.ambientQA[i]?.stop!==null,idx,{timeout:2000});
   await wait(100);const row=(await report())[idx];assert(row.stop>=row.started);assert(row.stop-row.started<row.samples/24+120, label+JSON.stringify(row));
 };
 const quiet=async(label,ms=2000)=>{const n=(await report()).length;await wait(ms);assert.equal((await report()).length,n,label+' new PCM while blocked');};
 try{
  await page.goto(origin);await page.waitForSelector('#glcanvas[data-menu-page=title]');
  for(const y of [309,245,601])await menu(y);
  await mode('playing');const initial=await next(0);const seen=new Set([initial[1].samples]);
  // Use a fresh isolated context for an artificial event. A headless tab that
  // failed to demonstrate genuine focus loss cannot prove focus restoration.
  if(syntheticOnly){
    const idx=initial[0];
    await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
    await checkStopped(idx,'synthetic blur event');
    const q=await report();assert.deepEqual(errors,[]);
    console.log('PASS synthetic blur in fresh context (not genuine focus loss)',JSON.stringify({touch,syntheticBlurEvent:true,genuineFocusLost:false,events:q,blockedAudio:stats.media}));
    return;
  }

  // Ordinary weather cycle only; latest context chooses sound at next scheduled edge.
  if(!touch){
   for(let i=0;i<3 && !(seen.has(23040)&&seen.has(28800));i++){
    const n=(await report()).length;await key('F8');const [,r]=await next(n);seen.add(r.samples);
   }
   assert(seen.has(23040)&&seen.has(28800),'ordinary rain/leaves contexts missing');
  }
  // Wait for a fresh active PCM to avoid merely observing its natural end.
  let [idx]=await fresh();await muted();await checkStopped(idx,'mute');await quiet('muted');
  await muted();await quiet('unmute no replay',260);
  [idx]=await fresh();await pause();await mode('menu');await checkStopped(idx,'pause');await quiet('paused');
  await menu(330);await mode('playing');await quiet('resume no replay',260);
  [idx]=await fresh();
  const other=await ctx.newPage();await other.goto('about:blank');await other.bringToFront();
  let actualFocus=false;
  try{await page.waitForFunction(()=>!document.hasFocus()||document.hidden,undefined,{timeout:2500});actualFocus=true;}catch{}
  if(actualFocus){await checkStopped(idx,'focus lost');await quiet('background');}
  else {console.log('LIMIT: headless second tab did not cause observable genuine focus loss');}
  await other.close();await page.bringToFront();
  if(actualFocus)await quiet('focus return no replay',260);
  const q=await report();for(const r of q){assert.equal(r.rate,24000);assert.equal(r.mode,'playing');assert(r.peak>0.002&&r.peak<=0.090001,JSON.stringify(r));assert(r.gain>0&&r.gain<=.25,JSON.stringify(r));assert(r.ends.every(x=>x===0));}
  const result={touch,seen:[...new Set(q.map(r=>r.samples))].sort((a,b)=>a-b),genuineFocusLost:actualFocus,syntheticBlurEvent:false,blockedAudio:stats.media,events:q,errors};
  assert.deepEqual(errors,[]);
  console.log('DETAIL',JSON.stringify(result));

  console.log('PASS',touch?'TOUCH EMULATOR':'KEYBOARD',JSON.stringify({seen:result.seen,events:q.length,focus:actualFocus,blockedAudio:stats.media}));
 }finally{await ctx.close();}
}
(async()=>{await new Promise(r=>server.listen(0,'127.0.0.1',r));let browser;try{
 const origin='http://127.0.0.1:'+server.address().port+'/';browser=await launch();
 await run(browser,origin,false);await run(browser,origin,true);await run(browser,origin,false,true);await run(browser,origin,true,true);check();console.log('PASS: actual local ordinary gameplay PCM scheduling; no recorded audio served or listening claim');
}finally{if(browser)await browser.close();await new Promise(r=>server.close(r));}})().catch(e=>{console.error(e);process.exitCode=1;});
