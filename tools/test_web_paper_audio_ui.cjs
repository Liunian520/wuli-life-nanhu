// Actual ordinary map and photo UI; this may run against same archived WASM
// with changed JS only, or a full same-commit WASM. No recorded audio served.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),http=require('node:http');
const {chromium}=require('playwright');
const root=path.resolve(process.argv[2]),out=path.resolve(process.argv[3]);fs.mkdirSync(out,{recursive:true});
let media=0;
const server=http.createServer((q,r)=>{const name=new URL(q.url,'http://localhost').pathname.slice(1)||'index.html';if(/\.(mp3|ogg|wav|flac|m4a)$/i.test(name)){media++;return r.writeHead(403).end();}const type={html:'text/html',js:'application/javascript',css:'text/css',wasm:'application/wasm',json:'application/json',png:'image/png',svg:'image/svg+xml'}[name.split('.').at(-1)];const f=path.join(root,name);if(!type||!/^[-\w.]+$/.test(name)||!fs.existsSync(f))return r.writeHead(404).end();r.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'});fs.createReadStream(f).pipe(r);});
function instrument(){
 const rows=new WeakMap(),start=AudioBufferSourceNode.prototype.start,stop=AudioBufferSourceNode.prototype.stop,disconnect=AudioNode.prototype.disconnect;
 window.audioQA={rows:[],tag:null,blurNext:false};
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
 let requests=0;await ctx.route('**/*',r=>{const u=new URL(r.request().url());if(/\.(mp3|ogg|wav|flac|m4a)$/i.test(u.pathname)||r.request().resourceType()==='media'){requests++;return r.abort();}return u.origin===origin?r.continue():r.abort();});
 const p=await ctx.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));p.setDefaultTimeout(25000);await p.addInitScript(instrument);
 const wait=ms=>p.waitForTimeout(ms),mode=m=>p.waitForSelector('#glcanvas[data-mode="'+m+'"]');
 const clickMenu=async(y)=>{const scale=Math.min(width/720,height/720),x=Math.min(width*.076,128*scale)+96*scale;if(touch)await p.touchscreen.tap(x,y*scale);else await p.mouse.click(x,y*scale);await wait(250);};
 const tap=async s=>{let b=await p.locator(s).boundingBox();assert(b&&b.width>0,s);await p.touchscreen.tap(b.x+b.width/2,b.y+b.height/2);await wait(80);};
 const key=async k=>{await p.keyboard.press(k,{delay:35});await wait(80);};
 const mapOpen=()=>touch?tap('#play .map-button[data-code="KeyM"]'):key('m'), mapClose=()=>touch?tap('#panels [data-code="Escape"]'):key('m');
 const extra=async c=>{await tap('#more');await tap('#extras [data-code="'+c+'"]');};
 const tag=async(t)=>p.evaluate(t=>audioQA.tag=t,t);
 const row=async(t)=>{await p.waitForFunction(t=>audioQA.rows.some(x=>x.tag===t&&x.ended!==null),t,{timeout:3500});let rows=await p.evaluate(t=>audioQA.rows.filter(x=>x.tag===t),t);assert.equal(rows.length,1,JSON.stringify(rows));return rows[0];};
 try{
  await p.goto(origin);await p.waitForSelector('#glcanvas[data-menu-page=title]');for(const y of[309,245,601])await clickMenu(y);await mode('playing');await wait(350);
  await tag('open-normal');await mapOpen();await mode('map');const open=await row('open-normal');
  await tag('close-normal');await mapClose();await mode('playing');const close=await row('close-normal');
  assert.equal(open.kind,'paper-open');assert.equal(close.kind,'paper-close');assert.equal(open.stops,0);assert.equal(close.stops,0);
  await tag('open-synthetic-blur');await p.evaluate(()=>audioQA.blurNext=true);await mapOpen();await mode('map');const blur=await row('open-synthetic-blur');
  await tag('close-after-blur');await mapClose();await mode('playing');await row('close-after-blur');
  await tag('photo-normal');if(touch)await extra('KeyK');else await key('k');await wait(1350);if(touch)await tap('#action');else await key('g');
  const photo=await row('photo-normal');assert.equal(photo.kind,'photo');assert.equal(photo.stops,0);
  const result={touch,actualOrdinaryMapAndPhoto:true,syntheticBlurNotGenuine:true,open,close,blur,photo,requests,errors,allRows:await p.evaluate(()=>audioQA.rows)};
  assert.deepEqual(errors,[]);assert.equal(requests,0);
    if(process.argv.includes('--expect-fixed')){
      assert.equal(open.disconnects,1);assert.equal(close.disconnects,1);
      assert.equal(blur.stops,1);assert.equal(blur.disconnects,1);
      assert.equal(photo.disconnects,1);
    }
    fs.writeFileSync(path.join(out,touch?'touch.json':'keyboard.json'),JSON.stringify(result,null,2));console.log('PASS',JSON.stringify({touch,openDisconnect:open.disconnects,closeDisconnect:close.disconnects,paperBlurStops:blur.stops,paperBlurDisconnect:blur.disconnects,photoDisconnect:photo.disconnects,requests,errors}));
 }finally{await ctx.close();}
}
(async()=>{await new Promise(r=>server.listen(0,'127.0.0.1',r));let b;try{const origin='http://127.0.0.1:'+server.address().port;b=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});await run(b,origin,false);await run(b,origin,true);assert.equal(media,0);}finally{if(b)await b.close();await new Promise(r=>server.close(r));}})().catch(e=>{console.error(e);process.exitCode=1;});
