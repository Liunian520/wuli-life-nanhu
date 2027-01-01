'use strict';
// Isolated policy test: no browser/GPU or network beyond the fixture loopback.
const assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path');
const {fixture}=require('./fixture.cjs');
const names=['index.html','touch.css','touch.js','delivery.js','controls.js','mq_js_bundle.js','nanhu.wasm'];
const root=fs.mkdtempSync(path.join(os.tmpdir(),'nanhu-ordinary-fixture-test-'));
(async()=>{
  try{
    for(const name of names)fs.writeFileSync(path.join(root,name),'local sample');
    const sentinel=path.join(root,'unlisted.txt');fs.writeFileSync(sentinel,'never serve');
    process.argv=[process.argv[0],process.argv[1],root];
    const f=fixture('policy-test');
    fs.writeFileSync(path.join(root,'index.html'),'later edit not served');
    await new Promise(r=>f.server.listen(0,'127.0.0.1',r));
    const url='http://127.0.0.1:'+f.server.address().port;
    try{
      let r=await fetch(url+'/index.html?v=test');assert.equal(r.status,200);assert.equal(await r.text(),'local sample');
      r=await fetch(url+'/unlisted.txt');assert.equal(r.status,404);
      r=await fetch(url+'/other.bin');assert.equal(r.status,404);
      r=await fetch(url+'/index.html',{method:'POST'});assert.equal(r.status,404);
      // A local nonexistent media request is intentionally rejected without bytes.
      r=await fetch(url+'/dummy.mp3');assert.equal(r.status,403);assert.equal(await r.text(),'');
      let handler,wsHandler,actions=[];
      await f.route({route:async(_pattern,fn)=>{handler=fn;},routeWebSocket:async(_pattern,fn)=>{wsHandler=fn;}},url);
      function request(target,type='script'){
        handler({request:()=>({url:()=>target,resourceType:()=>type}),abort:()=>actions.push('abort'),continue:()=>actions.push('allow')});
      }
      request(url+'/controls.js');request('https://example.invalid/');request(url+'/dummy.wav');
      wsHandler({close:()=>actions.push('close')});assert.deepEqual(actions,['allow','abort','abort','close']);
            assert.deepEqual(f.stats,{media:2,foreign:2,requests:1});
      // Exercise the positive ordinary witness helper without a game or GPU.
      let init,mode='menu';
      await f.installOrdinaryWitness({addInitScript:async fn=>{init=fn;}});
      const sandbox={window:{},document:{querySelector:()=>({dataset:{mode}})},
        WebAssembly:{instantiate:(_mod,imports)=>imports}};
      require('node:vm').runInNewContext('('+init.toString()+')()',sandbox);
      const imports=sandbox.WebAssembly.instantiate(null,{env:{nanhu_ambient_play:()=>7}});
      assert.equal(imports.env.nanhu_ambient_play(),7);assert.equal(sandbox.window.ordinaryWitness,0);
      mode='playing';assert.equal(imports.env.nanhu_ambient_play(),7);
      assert.equal(sandbox.window.ordinaryWitness,1);
      assert.equal(fs.readFileSync(sentinel,'utf8'),'never serve');
      console.log('PASS local server allowlist, blocked media and foreign requests, blocked WebSocket, no protected file access');
    }finally{await new Promise(r=>f.server.close(r));}
  }finally{
    // Exact test-owned temporary files, never recursive removal.
    for(const name of [...names,'unlisted.txt']){const file=path.join(root,name);if(fs.existsSync(file))fs.unlinkSync(file);}
    fs.rmdirSync(root);
  }
})().catch(e=>{console.error(e);process.exitCode=1;});
