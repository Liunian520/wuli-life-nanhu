// Dedicated disposable Edge instance. Playwright forces focus on every attached
// page, so use CDP directly to observe real hide/freeze and detach before discard.
const assert=require('node:assert/strict');
const {spawn}=require('node:child_process');
const {once}=require('node:events');
const fs=require('node:fs'),path=require('node:path'),os=require('node:os'),http=require('node:http');
const exe=process.env.EDGE_EXE || path.join(process.env['ProgramFiles(x86)'],'Microsoft/Edge/Application/msedge.exe');
const root=path.resolve(__dirname,'../web');
const wasm=fs.readFileSync(path.join(root,'nanhu.wasm'));
const hash=require('node:crypto').createHash('sha256').update(wasm).digest('hex');
const gzip=require('node:zlib').gzipSync(wasm);
const manifest={'nanhu.wasm':{hash,size:wasm.length,parts:['current.gz']}};
const loader=fs.readFileSync(path.join(root,'delivery.js'),'utf8')
  .replace('/*PUBLIC_ASSETS*/null',JSON.stringify(manifest));
let transfers=0;
const profile=fs.mkdtempSync(path.join(os.tmpdir(),'nh-bg-'));
const wait=t=>new Promise(r=>setTimeout(r,t));
async function until(fn,ms=15000){
  const end=Date.now()+ms;
  do{const result=await fn();if(result)return result;await wait(150);}while(Date.now()<end);
  throw Error('timeout: '+String(fn).slice(0,140));
}
const types={html:'text/html',js:'application/javascript',wasm:'application/wasm',css:'text/css'};
const server=http.createServer((req,res)=>{
  const name=req.url.split('?')[0].slice(1)||'index.html';
  const type=types[path.extname(name).slice(1)];
  if(name==='current.gz'||name==='nanhu.wasm'){
    transfers++;
    return res.writeHead(200,{'Cache-Control':'no-store'}).end(name==='current.gz'?gzip:wasm);
  }
  if(name==='blank')return res.writeHead(200,{'Content-Type':'text/html'}).end('<title>other page</title>');
  if(!type||!/^[\w.-]+$/.test(name)||!fs.existsSync(path.join(root,name)))return res.writeHead(404).end();
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store',
    'Content-Security-Policy':"default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:"});
  if(name==='delivery.js')return res.end(loader);
  if(name==='controls.js')res.write('('+observe.toString()+')();\n');
  fs.createReadStream(path.join(root,name)).pipe(res);
});
let child,ws,seq=0;
const pending=new Map();
function send(method,params={},sessionId){
  const id=++seq;
  return new Promise((resolve,reject)=>{
    const timeout=setTimeout(()=>{pending.delete(id);reject(Error('CDP timeout '+method));},15000);
    pending.set(id,m=>{clearTimeout(timeout);if(m.error)reject(Error(m.error.message));else resolve(m.result);});
    ws.send(JSON.stringify({id,method,params,sessionId}));
  });
}
async function attach(targetId){
  const {sessionId}=await send('Target.attachToTarget',{targetId,flatten:true});
  const call=(method,params)=>send(method,params,sessionId);
  return {targetId,call,detach:()=>send('Target.detachFromTarget',{sessionId}),
    async eval(expression){
      const v=await call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
      if(v.exceptionDetails)throw Error(v.exceptionDetails.exception?.description||v.exceptionDetails.text);
      return v.result.value;
    }};
}
async function create(url){
  const {targetId}=await send('Target.createTarget',{url});
  return attach(targetId);
}
const observe=()=>{
  const qa=window.qa={seen:[0,[]],events:[]};
  for(const type of ['visibilitychange','freeze','resume','pageshow','pagehide'])
    window.addEventListener(type,e=>qa.events.push([type,document.visibilityState,e.isTrusted]),true);
  const instantiate=WebAssembly.instantiate;
  WebAssembly.instantiate=function(mod,imports){
    const e=imports.env;
    qa.prefs=e.nanhu_preferences;qa.store=e.nanhu_store;
    const read=e.nanhu_record;
    e.nanhu_record=i=>qa.seen[1][i]=read(i);
    e.nanhu_preferences=v=>{const result=qa.prefs(v);if(v<0)qa.seen[0]=result;return result;};
    return instantiate.apply(this,arguments);
  };
};
(async()=>{
  await new Promise(r=>server.listen(0,'127.0.0.1',r));
  const origin='http://127.0.0.1:'+server.address().port;
  child=spawn(exe,['--headless=new','--no-first-run','--no-default-browser-check','--disable-background-networking',
    '--disable-sync','--mute-audio','--remote-debugging-port=0','--user-data-dir='+profile,'about:blank'],
    {windowsHide:true,stdio:'ignore'});
  const file=path.join(profile,'DevToolsActivePort');
  await until(()=>fs.existsSync(file)&&fs.readFileSync(file,'utf8').includes('/devtools/browser/'));
  const [port,endpoint]=fs.readFileSync(file,'utf8').trim().split(/\r?\n/);
  ws=new WebSocket('ws://127.0.0.1:'+port+endpoint);
  ws.onmessage=e=>{const m=JSON.parse(e.data);pending.get(m.id)?.(m);pending.delete(m.id);};
  await once(ws,'open');
  const game=await create('about:blank');
  await game.call('Emulation.setDeviceMetricsOverride',{width:844,height:390,deviceScaleFactor:1.5,mobile:true});
  await game.call('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:5});
  await game.call('Page.enable');
  await game.call('Page.navigate',{url:origin+'/'});
  const ready="document.querySelector('canvas')?.dataset.mode==='menu'";
  await until(()=>game.eval(ready),40000);
  assert.deepEqual(await game.eval('[qa.prefs(65864),qa.store(3,6100,9200)]'),[1,1]);
  await until(()=>game.eval("JSON.stringify(qa.seen)==='[65864,[3,6100,9200]]'"));
  const other=await create(origin+'/blank');
  await until(()=>other.eval('document.title==="other page"'));
  await until(()=>game.eval('document.hidden'));
  await game.call('Page.setWebLifecycleState',{state:'frozen'});
  await wait(300);
  await other.eval("localStorage.setItem('nanhu.settings.v1','65896');localStorage.setItem('nanhu.records.v1','[7,5800,9200]')");
  await game.call('Page.setWebLifecycleState',{state:'active'});
  await send('Target.activateTarget',{targetId:game.targetId});
  await until(()=>game.eval("!document.hidden && JSON.stringify(qa.seen)==='[65896,[7,5800,9200]]'"));
  const events=await game.eval('qa.events');
  console.log('events',JSON.stringify(events));
  for(const type of ['freeze','resume','visibilitychange'])assert(events.some(e=>e[0]===type&&e[2]),type);
  console.log('PASS hidden, frozen, resumed and read peer edits');
  await send('Target.closeTarget',{targetId:other.targetId});
  const panel=await create('edge://discards/');
  await until(()=>game.eval('document.hidden'));
  await game.detach();
  const rowForHost=host=>{
    const find=node=>[...node.querySelectorAll('tr')].find(r=>r.innerText.includes(host)) ||
      [...node.querySelectorAll('*')].filter(e=>e.shadowRoot).map(e=>find(e.shadowRoot)).find(Boolean);
    return find(document);
  };
  const row='('+rowForHost.toString()+')('+JSON.stringify(origin)+')';
  const status=()=>panel.eval(row+'?.innerText');
  console.log('before discard',await until(status));
  await panel.eval("[..."+row+".querySelectorAll('[is=action-link]')].find(x=>x.innerText.includes('Urgent Discard')).click()");
  await wait(1800);
  await panel.call('Page.reload');
  await wait(700);
  const state=await until(status);
  console.log('discard state',state);
  assert.match(state,/discarded/i);
  await panel.eval("[..."+row+".querySelectorAll('[is=action-link]')].find(x=>x.innerText.includes('[Load]')).click()");
  await wait(900);
  const target=await until(async()=>(await send('Target.getTargets')).targetInfos.find(t=>t.url===origin+'/'));
  await send('Target.activateTarget',{targetId:target.targetId});
  const restored=await attach(target.targetId);
  await until(()=>restored.eval(ready),40000);
  const result=await restored.eval("[document.wasDiscarded,localStorage.getItem('nanhu.settings.v1'),JSON.parse(localStorage.getItem('nanhu.records.v1'))]");
  assert.deepEqual(result,[true,'65896',[7,5800,9200]]);
  assert.deepEqual(await restored.eval('qa.seen'),[65896,[7,5800,9200]]);
  assert.equal(transfers,1);
  assert(await restored.eval("caches.open('nanhu-assets-v1').then(c=>c.keys()).then(keys=>keys.some(k=>k.url.endsWith('/"+hash+"')))"));
  console.log('PASS browser discard, restored menu and storage, no WASM refetch',result);
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(async()=>{
  if(ws?.readyState===1) {
    const closed=once(ws,'close');
    ws.send(JSON.stringify({id:++seq,method:'Browser.close'}));
    await closed;await wait(600);
  }
  if(child&&child.pid&&child.exitCode===null){
    const exited=once(child,'exit');
    const timeout=setTimeout(()=>child.kill('SIGKILL'),5000);
    await exited;clearTimeout(timeout);
  }
  ws?.close();server.close();
  fs.rmSync(profile,{recursive:true,force:true,maxRetries:8,retryDelay:250});
});
