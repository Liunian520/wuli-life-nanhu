// Exercise the actual wasm bridge with isolated device storage and reordered replies.
const vm = require('node:vm');
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const source = readFileSync(require.resolve('../web/controls.js'),'utf8');
const storage = new Map();
const requests = [];
function openGame() {
  const env = {};
  const bus = {addEventListener() {}, setAttribute() {}, querySelector(){return this;}};
  const window = {...bus, crypto: require('node:crypto').webcrypto, localStorage:{
    getItem:key=>storage.get(key)??null, setItem:(key,value)=>storage.set(key,value)
  }};
  const document = {...bus,getElementById:()=>bus};
  const wasm_memory = {buffer:new ArrayBuffer(2048)};
  const buf = Buffer.from(wasm_memory.buffer);
  vm.runInNewContext(source, {
    window, document, wasm_memory, location:{protocol:'http:'}, load(){},
    setTimeout, clearTimeout, AbortController, TextEncoder, TextDecoder,
    fetch:(url, options)=>new Promise(resolve=>requests.push({url,options,resolve})),
    miniquad_add_plugin:plugin=>plugin.register_plugin({env})
  });
  function device(){
    return buf.toString('utf8',0,env.nanhu_lb_device(0,64));
  }
  function start(path,body=null,headers={'X-LB-Guest-Token':'lngt1.mock.session'}){
    const request = {path:'/api/v1/app/leaderboards/'+path,body,headers};
    return env.nanhu_lb_start(0,buf.write(JSON.stringify(request)));
  }
  function read(id){
    const n=env.nanhu_lb_read(id,0,buf.length);
    return JSON.parse(buf.toString('utf8',0,n));
  }
  return {env,device,start,read,window};
}
(async()=>{
  const a=openGame();
  const key=a.device();
  assert.match(key,/^[a-f0-9]{64}$/);
  const b=openGame();
  assert.equal(b.device(),key);
  const refused=b.start('campus_trial/me',null,{'X-LB-Device-Key':key});
  assert.equal(b.env.nanhu_lb_status(refused),-1);
  assert.equal(requests.length,0);
  const registration=b.start('device-session',{}, {'X-LB-Device-Key':key});
  const session=requests.shift();
  assert.equal(session.url,'https://app.liunianai.cn/api/v1/app/leaderboards/device-session');
  assert.equal(session.options.headers['X-LB-Device-Key'],key);
  assert.equal(session.options.redirect,'error');
  session.resolve({status:200,text:async()=>'{"data":{"guest_token":"lngt1.mock.session","expires_in":3600}}'});
  await new Promise(setImmediate);
  assert.equal(b.read(registration).data.expires_in,3600);
  const run=b.start('invasion_score/runs',{partition_key:'default'});
  const me=b.start('campus_trial/me');
  assert.equal(requests[0].options.method,'POST');
  assert.equal(requests[0].options.headers['X-LB-Guest-Token'],'lngt1.mock.session');
  assert.equal(requests[1].options.headers['X-LB-Guest-Token'],'lngt1.mock.session');
  assert.ok(requests.every(r=>!("X-LB-Device-Key" in r.options.headers)));
  requests[1].resolve({status:200,text:async()=>'{"name":"南湖"}'});
  await new Promise(setImmediate);
  assert.equal(b.env.nanhu_lb_status(run),0);
  assert.equal(b.read(me).name,'南湖');
  requests[0].resolve({status:201,text:async()=>'{"uid":"ok"}'});
  await new Promise(setImmediate);
  assert.equal(b.read(run).uid,'ok');
  assert.equal(b.env.nanhu_lb_status(run),0);
  const result={run_uid:'d1',idempotency_key:'d1',partition_key:'default',score_value:30549,
    duration_ms:54000,metadata:{cleared:3,wave_kills:5,flawless:1,edition:'standard'}};
  for(const [suffix,body] of [['/runs',{partition_key:'default'}],['/submit',result],['/me',null],['',null]]){
    const route='library_defense'+suffix;
    const id=b.start(route,body);
    const req=requests.at(-1);
    assert.equal(req.url,'https://app.liunianai.cn/api/v1/app/leaderboards/'+route);
    assert.equal(req.options.method ?? 'GET',body?'POST':'GET');
    if(body)assert.deepEqual(JSON.parse(req.options.body),body);
    req.resolve({status:200,text:async()=>'{"ok":true}'});
    await new Promise(setImmediate);
    assert(b.read(id).ok);
  }
  Object.defineProperty(b.window,'localStorage',{get(){throw new Error('disabled')}});
  assert.equal(b.device(),'');
  assert.equal(a.device(),key);
  console.log('Browser guest persistence, unavailable storage and concurrent responses passed');
})().catch(e=>{console.error(e); process.exitCode=1;});
