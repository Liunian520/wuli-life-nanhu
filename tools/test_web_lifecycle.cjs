// Local Standard and an archived, unmodified public site. No live requests.
// Run with Node + Playwright Edge, passing the public fixture's 16-digit id.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),http=require('node:http');
const {once}=require('node:events');
const {createHash}=require('node:crypto');
const id=process.argv[2];
assert.match(id,/^[a-f0-9]{16}$/);
const root=path.resolve(__dirname,'../web'),archive=path.resolve(__dirname,'../output/public-web',id,'site');
const moduleInfo=dir=>{
  const data=fs.readFileSync(path.join(dir,'nanhu.wasm'));
  return {hash:createHash('sha256').update(data).digest('hex'),size:data.length,parts:[]};
};
const info=moduleInfo(root),old=moduleInfo(archive);
assert.notEqual(old.hash,info.hash);
const loader=fs.readFileSync(path.join(root,'delivery.js'),'utf8')
  .replace('/*PUBLIC_ASSETS*/null',JSON.stringify({'nanhu.wasm':{...info,parts:['local.gz']}}));
const gzip=require('node:zlib').gzipSync(fs.readFileSync(path.join(root,'nanhu.wasm')));
const transfers=[];
const mime={html:'text/html',js:'application/javascript',wasm:'application/wasm',css:'text/css',bin:'application/octet-stream',gz:'application/octet-stream'};
const server=http.createServer((req,res)=>{
  const [,version,file]=req.url.split('?')[0].split('/');
  if(version==='blank')return res.writeHead(200,{'Content-Type':'text/html'}).end('<title>Test</title>');
  const name=file||'index.html',type=mime[path.extname(name).slice(1)];
  const dir=version==='legacy'?archive:version==='current'?root:null;
  if(name.endsWith('.mp3'))return res.writeHead(204).end();
  if(!dir || !type || !/^[\w.-]+$/.test(name))return res.writeHead(404).end();
  res.setHeader('Cache-Control','no-store');res.setHeader('Content-Type',type);
  if(name.startsWith('nanhu')||name==='local.gz')transfers.push(version+'/'+name);
  if(dir===root && name==='delivery.js')return res.end(loader);
  if(dir===root && name==='local.gz')return res.end(gzip);
  if(!fs.existsSync(path.join(dir,name)))return res.writeHead(404).end();
  fs.createReadStream(path.join(dir,name)).pipe(res);
});
const wait=t=>new Promise(r=>setTimeout(r,t));
const profile=fs.mkdtempSync(path.join(os.tmpdir(),'nh-web-life-'));
let ctx,origin;
const errors=[];
async function launch(){
  ctx=await chromium.launchPersistentContext(profile,{
    channel:'msedge',headless:true,args:['--enable-automation','--mute-audio'],
    isMobile:true,hasTouch:true,viewport:{width:844,height:390},deviceScaleFactor:1.5,
    serviceWorkers:'block'
  });
  ctx.setDefaultTimeout(12000);
  await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
  ctx.on('weberror',e=>errors.push(e.error().message));
  await ctx.addInitScript(()=>{
    const qa=window.qa={seen:[0,[]]};
    qa.raw=()=>[Number(localStorage.getItem('nanhu.settings.v1')),JSON.parse(localStorage.getItem('nanhu.records.v1'))];
    const instantiate=WebAssembly.instantiate;
    WebAssembly.instantiate=function(mod,imports){
      const e=imports.env;
      qa.prefs=e.nanhu_preferences;qa.store=e.nanhu_store;
      const read=e.nanhu_record;
      e.nanhu_record=i=>qa.seen[1][i]=read(i);
      e.nanhu_preferences=v=>{
        const result=qa.prefs(v);
        if(v<0)qa.seen[0]=result;
        return result;
      };
      return instantiate.apply(this,arguments);
    };
  });
}
async function killTestBrowser(){
  // Verify the browser belongs to this test before stopping only its main process.
  const browser=ctx.browser(),cdp=await browser.newBrowserCDPSession();
  const args=(await cdp.send('Browser.getBrowserCommandLine')).arguments;
  assert(args.includes('--user-data-dir='+profile));
  const processes=(await cdp.send('SystemInfo.getProcessInfo')).processInfo.filter(p=>p.type==='browser');
  assert.equal(processes.length,1);
  const pid=processes[0].id;
  assert(Number.isInteger(pid)&&pid>1&&pid!==process.pid);
  const closed=once(browser,'disconnected');
  process.kill(pid,'SIGKILL');
  await closed;
  ctx=null;
  await wait(1000);
  console.log('test browser main process forcibly terminated');
}
const menu=p=>p.waitForSelector('#glcanvas[data-mode="menu"]',{timeout:40000});
async function open(version){
  const p=await ctx.newPage();
  await p.goto(origin+'/'+version+'/');
  await menu(p);
  return p;
}
const save=async(p,settings,row)=>assert.deepEqual(await p.evaluate(([s,r])=>[qa.prefs(s),qa.store(...r)],[settings,row]),[1,1]);
const read=async p=>p.evaluate(()=>[qa.raw(),qa.seen,Object.keys(localStorage).filter(k=>k.includes('.pending.')).length]);
const synced=(p,expected)=>p.waitForFunction(v=>[qa.raw(),qa.seen].every(s=>JSON.stringify(s)===JSON.stringify(v)) &&
    !Object.keys(localStorage).some(k=>k.includes('.pending.')),expected,{timeout:7000});
async function cache(p){
  const result=await p.evaluate(async()=>{
    const store=await caches.open('nanhu-assets-v1'),hashes=[];
    for(const key of await store.keys()){
      if(!key.url.includes('/nanhu.wasm/'))continue;
      const bytes=await (await store.match(key)).arrayBuffer();
      const hash=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),x=>x.toString(16).padStart(2,'0')).join('');
      if(!key.url.endsWith('/'+hash))throw Error('wrong version bytes');
      hashes.push(hash);
    }
    return hashes.sort();
  });
  assert.deepEqual(result,[old.hash,info.hash].sort());
}
(async()=>{
  await new Promise(r=>server.listen(0,'127.0.0.1',r));
  origin='http://127.0.0.1:'+server.address().port;
  await launch();
  const blank=ctx.pages()[0];
  await blank.goto(origin+'/blank');
  await blank.evaluate(()=>{
    localStorage.setItem('nanhu.settings.v1','328');
    localStorage.setItem('nanhu.records.v1','[1,6500,9700]');
  });
  const legacy=await open('legacy'),p=await open('current');
  await cache(p);
  const v1=[65864,[3,6000,9700]];
  await save(p,...v1);await synced(p,v1);
  console.log('both menus',old.hash,info.hash,transfers.splice(0));
  await legacy.bringToFront();
  // Old page still has the initial snapshot; change sensitivity and a medal.
  await save(legacy,360,[5,6500,9200]);
  await p.bringToFront();
  await wait(1400);
  const afterLegacy=await read(p);
  console.log('mixed tabs',JSON.stringify(afterLegacy));
  // Save again in current, then drop the current page before a stale write.
  const v2=[131432,[11,5800,9200]];
  await save(p,...v2);await synced(p,[v2[0],[15,5800,9200]]);
  await p.close({runBeforeUnload:false});
  await save(legacy,361,[21,6400,8900]);
  const reopened=await open('current');
  await wait(900);
  const afterDrop=await read(reopened);
  console.log('after legacy save while current absent',JSON.stringify(afterDrop));
  await cache(reopened);await legacy.close();
  // Leave both journal entries pending on a held lock, across browser death.
  await reopened.evaluate(()=>new Promise(resolve=>{
    navigator.locks.request('nanhu:save-v1',()=>new Promise(()=>resolve(true)));
  }));
  await save(reopened,afterDrop[0][0]|1024,[32,5500,0]);
  const queued=await read(reopened);
  assert.equal(queued[2],2);
  console.log('queued before kill',JSON.stringify(queued));
  // Allow Chromium's storage service to write its log; the lock still prevents compaction.
  await wait(2600);
  await killTestBrowser();
  await launch();
  const restart=await open('current');await wait(1200);
  const afterKill=await read(restart);
  console.log('process restart',JSON.stringify(afterKill),transfers);
  await cache(restart);
  const oldAgain=await open('legacy');
  await cache(oldAgain);
  assert.deepEqual(await oldAgain.evaluate(()=>qa.seen),afterKill[0]);
  console.log('PASS legacy game reads merged settings and records after restart');
  assert.deepEqual(transfers,[]);
  console.log('PASS both versions use their own verified bytes without another transfer');
  assert.deepEqual(afterKill,[[queued[0][0]|1024,[queued[0][1][0]|32,5500,8900]],[queued[0][0]|1024,[queued[0][1][0]|32,5500,8900]],0]);
  console.log('PASS two pending saves recovered after process kill');
  assert.deepEqual(errors,[]);
  const merged=[65896,[7,6000,9200]],recovered=[131433,[31,5800,8900]];
  assert.deepEqual(afterLegacy,[merged,merged,0]);
  assert.deepEqual(afterDrop,[recovered,recovered,0]);
  console.log('PASS mixed versions, stale writes and reload');
  await oldAgain.close();
  await restart.bringToFront();
  // No artificial delay between game readback and termination on this round.
  const latest=[afterKill[0][0]^8192,[63,5400,8700]];
  await save(restart,...latest);await synced(restart,latest);
  await killTestBrowser();
  await launch();
  const cold=await open('current');await wait(700);
  const immediate=await read(cold);
  console.log('immediate termination after game readback',JSON.stringify(immediate));
  await cache(cold);
  assert.deepEqual(immediate,[latest,latest,0]);
  assert.deepEqual(transfers,[]);
  assert.deepEqual(errors,[]);
  console.log('PASS immediate termination after game readback');
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(async()=>{
  if(ctx)await ctx.close();
  server.close();
  fs.rmSync(profile,{recursive:true,force:true,maxRetries:8,retryDelay:250});
});
