// Actual standard ordinary observation UI plus original short PCM. No audio media playback.
// Invoke through tools/test_ordinary_web.cjs.
const assert=require('node:assert/strict');
const {fixture}=require('./fixture.cjs');
const {server,route,launch,check,stats,installOrdinaryWitness,requireOrdinary}=fixture('photo');
function instrument(){
 window.lifeQA=[];window.photoUploads=[];
 const protos=[window.WebGLRenderingContext?.prototype,window.WebGL2RenderingContext?.prototype].filter(Boolean);
 let lastRead=null;
 for(const proto of protos){
  const read=proto.readPixels;
  proto.readPixels=function(...args){
   const r=read.apply(this,args),w=args[2],h=args[3],d=args[6];
   if(d instanceof Uint8Array&&w>0&&h>0&&d.length===w*h*4){lastRead={w,h,d:d.slice(),at:performance.now()};}
   return r;
  };
  for(const [method,w,h] of [['texImage2D',3,4],['texSubImage2D',4,5]]){
   const fn=proto[method];if(typeof fn!=='function')continue;
   proto[method]=function(...args){
    const r=fn.apply(this,args);
    if(args[w]===480&&args[h]===270&&args[8]){
     const dst=args[8],row={method,at:performance.now(),mode:document.querySelector('#glcanvas')?.dataset.mode,matched:false,bytes:dst.length,mismatch:null};
     if(lastRead&&dst.length===480*270*4){
      const {w,h,d}=lastRead,F=Math.fround,scale=Math.min(F(w/480),F(h/270));
      let mismatches=0;
      for(let y=0;y<270;y++)for(let x=0;x<480;x++){
       const u=Math.trunc(F(F(w*0.5)+F(F(x-239.5)*scale))),v=Math.trunc(F(F(h*0.5)+F(F(y-134.5)*scale)));
       const src=((h-1-Math.min(v,h-1))*w+Math.min(u,w-1))*4,at=(y*480+x)*4;
       for(let c=0;c<4;c++){if(d[src+c]!==dst[at+c])mismatches++;}
      }
      row.sourceSize=[w,h];row.mismatch=mismatches;row.matched=mismatches===0;lastRead=null;
     }
     photoUploads.push(row);
    }
    return r;
   };
  }
 }
 const rows=new WeakMap(),start=AudioBufferSourceNode.prototype.start,stop=AudioBufferSourceNode.prototype.stop;
 AudioBufferSourceNode.prototype.start=function(...args){
  const ret=start.apply(this,args),b=this.buffer;
  if(!this.loop&&b&&b.length===2400&&b.sampleRate===24000){
   const d=b.getChannelData(0);let peak=0,first=-1,last=-1,sign=2166136261;
   for(let i=0;i<d.length;i++){if(d[i]!==0){if(first<0)first=i;last=i;}peak=Math.max(peak,Math.abs(d[i]));sign=Math.imul(sign^(d[i]>0?1:d[i]<0?2:0),16777619)>>>0;}
   const photo=first===24&&last===1655;
   const row={photo,first,last,sign,peak,mode:document.querySelector('#glcanvas')?.dataset.mode,start:performance.now(),stop:null,ends:[d[0],d.at(-1)]};
   rows.set(this,row);lifeQA.push(row);
   if(photo&&window.lifeBlurOnStart){window.lifeBlurOnStart=false;queueMicrotask(()=>window.dispatchEvent(new Event('blur')));}
  }
  return ret;
 };
 AudioBufferSourceNode.prototype.stop=function(...args){const row=rows.get(this);if(row)row.stop=performance.now();return stop.apply(this,args);};
}
async function run(browser,origin,touch){
 const width=touch?844:1280,height=touch?390:720,errors=[];
 const ctx=await browser.newContext({viewport:{width,height},hasTouch:touch,isMobile:touch,serviceWorkers:'block'});
 await route(ctx,origin);
 const p=await ctx.newPage();await installOrdinaryWitness(p);await p.addInitScript(instrument);p.on('pageerror',e=>errors.push(e.message));p.setDefaultTimeout(25000);
 const wait=(ms)=>p.waitForTimeout(ms),mode=m=>p.waitForSelector('#glcanvas[data-mode="'+m+'"]');
 const menu=async y=>{let scale=Math.min(width/720,height/720),x=Math.min(width*.076,128*scale)+96*scale;if(touch)await p.touchscreen.tap(x,y*scale);else await p.mouse.click(x,y*scale);await wait(300);};
 const tap=async s=>{let b=await p.locator(s).boundingBox();assert(b&&b.width>0,s);await p.touchscreen.tap(b.x+b.width/2,b.y+b.height/2);await wait(100);};
 const key=async code=>{await p.keyboard.press(code,{delay:50});await wait(180);};
 const extra=async code=>{await tap('#more');await tap('#extras [data-code="'+code+'"]');};
 const observe=()=>touch?extra('KeyK'):key('k'),shutter=()=>touch?tap('#action'):key('g'),mute=()=>touch?extra('KeyP'):key('p'),pause=()=>touch?tap('#play [data-code="Escape"]'):key('Escape');
 const rows=()=>p.evaluate(()=>lifeQA.filter(x=>x.photo)),n=async()=> (await rows()).length;
 const photo=async()=>{await observe();await wait(1350);const before=await p.evaluate(()=>photoUploads.length);await shutter();await p.waitForFunction(before=>photoUploads.length>before,before,{timeout:3500});};
 const exact=async count=>{await p.waitForFunction(count=>lifeQA.filter(x=>x.photo).length===count,count,{timeout:3000});await wait(350);assert.equal(await n(),count);};
 try{
  await p.goto(origin);await p.waitForSelector('#glcanvas[data-menu-page=title]');
  for(const y of [309,245,601])await menu(y);await mode('playing');await requireOrdinary(p);await wait(400);
  assert.equal(await n(),0);
  await photo();await exact(1);await photo();await exact(2);
  await mute();await photo();await wait(450);assert.equal(await n(),2,'muted success emitted');
  await mute();await wait(400);assert.equal(await n(),2,'unmute replayed');await photo();await exact(3);
  await pause();await mode('menu');await wait(450);assert.equal(await n(),3,'pause emitted');
  await menu(330);await mode('playing');await wait(450);assert.equal(await n(),3,'resume replayed');
  // The headless focus event is synthetic, only the PCM source and ordinary UI action are real.
  await p.evaluate(()=>window.lifeBlurOnStart=true);await photo();await exact(4);
  const events=await rows();assert(events[3].stop!==null,'synthetic blur failed to stop the actual source');
  for(const row of events){assert.equal(row.mode,'playing');assert(row.peak>0.001&&row.peak<=0.039601);assert(row.ends.every(x=>x===0));assert.equal(row.sign,events[0].sign);}
  await wait(450);assert.equal(await n(),4,'blur replayed');assert.deepEqual(errors,[]);
  const uploads=await p.evaluate(()=>photoUploads);assert.equal(uploads.length,5);assert(uploads.every(u=>u.matched&&u.bytes===518400),JSON.stringify(uploads));const result={touch,detectedPhotoTextureUploads:uploads,realOrdinaryPhotoActions:4,mutedOrdinaryActionNoPCM:true,pauseResumeNoReplay:true,syntheticBlurActualSourceStop:true,genuineFocusLoss:false,audioRequests:stats.media,events,errors};
  console.log('DETAIL',JSON.stringify(result));
  console.log('PASS',JSON.stringify(result));
 }finally{await ctx.close();}
}
(async()=>{await new Promise(r=>server.listen(0,'127.0.0.1',r));let b;try{let origin='http://127.0.0.1:'+server.address().port;b=await launch();await run(b,origin,false);await run(b,origin,true);check();}finally{if(b)await b.close();await new Promise(r=>server.close(r));}})().catch(e=>{console.error(e);process.exitCode=1;});
