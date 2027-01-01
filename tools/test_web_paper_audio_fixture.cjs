// Actual local browser AudioContext, isolated controls.js bridge, intentionally
// synthetic non-musical PCM/ABI calls. No game progression or music assets.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),http=require('node:http');
const {chromium}=require('playwright');const controls=path.resolve(process.argv[2]),out=path.resolve(process.argv[3]);
fs.mkdirSync(out,{recursive:true});
const html='<!doctype html><meta charset="utf-8"><title>Ordinary audio lifecycle test fixture</title><button id="boot">Start isolated audio context</button><main id="stage"><canvas id="glcanvas" tabindex="0" width="320" height="180"></canvas><div id="message"></div></main><audio id="song"></audio><div id="record-warning" hidden></div><div id="name-panel" hidden><form id="name-form"><input id="nickname"><span id="name-hint"></span><button id="name-cancel" type="button">Cancel</button></form></div><div id="raid-load" hidden><span></span><button>Retry</button></div><div id="graphics-lost" hidden><button>Reload</button></div><script>window.env={};var wasm_memory={buffer:new ArrayBuffer(120004)};const pcm=new Float32Array(wasm_memory.buffer);let seed=1;for(let i=0;i<pcm.length;i++){seed=(Math.imul(seed,1664525)+1013904223)>>>0;pcm[i]=(seed/4294967296-.5)*0.008;}function load(){}function miniquad_add_plugin(plugin){plugin.register_plugin({env});}document.querySelector("#glcanvas").requestPointerLock=()=>Promise.resolve();</script><script src="/controls.js"></script><script>document.querySelector("#boot").onclick=()=>{env.nanhu_mode(5);env.nanhu_resume();env.nanhu_mode(1);};</script>';
let mediaRequests=0;
const server=http.createServer((q,r)=>{const u=new URL(q.url,'http://localhost');if(/\.(mp3|ogg|wav|flac|m4a)$/i.test(u.pathname)){mediaRequests++;return r.writeHead(403).end();}if(u.pathname==='/')return r.writeHead(200,{'Content-Type':'text/html'}).end(html);if(u.pathname==='/controls.js')return r.writeHead(200,{'Content-Type':'application/javascript'}).end(fs.readFileSync(controls));r.writeHead(404).end();});
function instrument(){
 const rows=new WeakMap(),links=new WeakMap(),gainRows=new WeakMap();
 const A=window.AudioContext;
 window.audioQA={events:[],label:null,context:null};
 window.AudioContext=class extends A{constructor(...args){super(...args);window.audioQA.context=this;}};
 const connect=AudioNode.prototype.connect,disconnect=AudioNode.prototype.disconnect,start=AudioBufferSourceNode.prototype.start,stop=AudioBufferSourceNode.prototype.stop;
 AudioNode.prototype.connect=function(target,...args){if(this instanceof AudioBufferSourceNode)links.set(this,target);return connect.call(this,target,...args);};
 AudioNode.prototype.disconnect=function(...args){
  const row=rows.get(this);if(row)row.disconnects++;
  const gainRow=gainRows.get(this);if(gainRow)gainRow.gainDisconnects++;
  return disconnect.apply(this,args);
 };
 AudioBufferSourceNode.prototype.start=function(...args){
  const ret=start.apply(this,args),row={label:audioQA.label,loop:this.loop,count:this.buffer?.length,started:performance.now(),stops:0,disconnects:0,gainDisconnects:0,ended:null};
  rows.set(this,row);audioQA.events.push(row);
  const link=links.get(this);if(link instanceof GainNode)gainRows.set(link,row);
  this.addEventListener('ended',()=>row.ended=performance.now());return ret;
 };
 AudioBufferSourceNode.prototype.stop=function(...args){const row=rows.get(this);if(row)row.stops++;return stop.apply(this,args);};
}
(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));let browser;
 try{
  const origin='http://127.0.0.1:'+server.address().port;
  browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio','--disable-gpu']});
  const ctx=await browser.newContext({viewport:{width:480,height:300},serviceWorkers:'block'});let blocked=0;await ctx.route('**/*',r=>{const u=new URL(r.request().url());if(/\.(mp3|ogg|wav|flac|m4a)$/i.test(u.pathname)||r.request().resourceType()==='media'){blocked++;return r.abort();}return u.origin===origin?r.continue():r.abort();});
  try{
   const page=await ctx.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.stack||e.message));await page.addInitScript(instrument);
   await page.goto(origin);await page.locator('#boot').click();await page.waitForFunction(()=>audioQA.context?.state==='running');
   const invalid=await page.evaluate(()=>{const names=[];audioQA.label='invalid';for(const ptr of [-4,3,wasm_memory.buffer.byteLength-4])try{env.nanhu_map_fold(ptr,3360,24000);}catch(e){names.push(e.name);}return names;});
   await page.evaluate(()=>{env.nanhu_mode(2);audioQA.label='map-natural';env.nanhu_map_fold(4,3360,24000);env.nanhu_mode(3);env.nanhu_mode(1);});
   await page.waitForTimeout(250);
   const mapBeforeBlur=await page.evaluate(()=>{audioQA.label='map-stress';for(let i=0;i<12;i++)env.nanhu_map_fold(4,3360,24000);const rows=audioQA.events.filter(x=>x.label==='map-stress');const before={started:rows.length,notStopped:rows.filter(x=>x.stops===0).length,disconnected:rows.filter(x=>x.disconnects>0).length};window.dispatchEvent(new Event('blur'));return before;});
   await page.waitForTimeout(250);
   await page.evaluate(()=>{env.nanhu_mode(1);audioQA.label='roam-natural';env.nanhu_roaming_foley(4,2880,24000);});
   await page.waitForTimeout(250);
   await page.evaluate(()=>{audioQA.label='roam-rotation';for(let i=0;i<5;i++)env.nanhu_roaming_foley(4,2880,24000);env.nanhu_roaming_silence();});
   await page.waitForTimeout(250);
   await page.evaluate(()=>{env.nanhu_mode(1);audioQA.label='paper-pause';env.nanhu_map_fold(4,3360,24000);env.nanhu_mode(5);});
   await page.waitForTimeout(200);
   const isolated=await page.evaluate(()=>{env.nanhu_mode(1);audioQA.label='isolated-roam';env.nanhu_roaming_foley(4,4320,24000);audioQA.label='isolated-paper';env.nanhu_map_fold(4,3360,24000);if(env.nanhu_map_silence)env.nanhu_map_silence();const r=audioQA.events.filter(x=>x.label.startsWith('isolated-')).map(x=>({label:x.label,stops:x.stops,disconnects:x.disconnects}));env.nanhu_roaming_silence();return r;});
   // Deliberately do not drive the shared motor bridge.
   await page.waitForTimeout(100);
   const events=await page.evaluate(()=>audioQA.events),map=events.filter(e=>e.label==='map-stress'),paperNatural=events.filter(e=>e.label==='map-natural'),roam=events.filter(e=>e.label==='roam-natural'),rotated=events.filter(e=>e.label==='roam-rotation');
   const report={syntheticBridge:true,realWebAudio:true,invalidPointerErrors:invalid,invalidStarted:events.filter(e=>e.label==='invalid').length,mapStarted:map.length,mapBeforeBlur,mapStopCalls:map.reduce((a,e)=>a+e.stops,0),mapDisconnected:map.filter(e=>e.disconnects>0).length,paperNatural,roamNatural:roam,roamRotated:rotated,paperPause:events.filter(e=>e.label==='paper-pause'),isolated,mediaRequests,blocked,errors};
   assert.deepEqual(errors,[]);assert.equal(mediaRequests,0);assert.equal(blocked,0);assert.equal(roam.length,1);assert(roam[0].ended!==null);assert.equal(paperNatural.length,1);assert(paperNatural[0].ended!==null);
   if(process.argv.includes('--expect-fixed')){
    assert.equal(invalid.length,0);assert.equal(report.invalidStarted,0);
    assert.equal(map.length,12);assert.equal(mapBeforeBlur.notStopped,4);assert.equal(mapBeforeBlur.disconnected,8);
    assert.equal(report.mapStopCalls,12);assert.equal(report.mapDisconnected,12);
    assert.equal(paperNatural[0].stops,0);assert.equal(paperNatural[0].disconnects,1);
    assert.equal(roam[0].disconnects,1);assert(rotated.every(e=>e.stops===1&&e.disconnects===1));
    assert.equal(report.paperPause[0].stops,1);assert.equal(report.paperPause[0].disconnects,1);
    assert.equal(isolated.find(x=>x.label==='isolated-paper').stops,1);
    assert.equal(isolated.find(x=>x.label==='isolated-roam').stops,0);
   }
   fs.writeFileSync(path.join(out,'fixture.json'),JSON.stringify(report,null,2));console.log(JSON.stringify(report,null,2));
  }finally{await ctx.close();}
 }finally{if(browser)await browser.close();await new Promise(r=>server.close(r));}
})().catch(e=>{console.error(e);process.exitCode=1;});
