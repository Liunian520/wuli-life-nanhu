// Exercise the current production loader on loopback with tiny versioned WASM
// fixtures. No external requests, credentials, workers or public package needed.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path'),http=require('node:http');
const {createHash}=require('node:crypto'),{gzipSync}=require('node:zlib');
const loader=fs.readFileSync(path.resolve(__dirname,'../web/delivery.js'),'utf8');
const assets={},requests=[];
let damaged=0;
for(let v=1;v<=5;v++){
  // Empty module with a version byte in a custom section.
  const data=Buffer.from([0,97,115,109,1,0,0,0,0,3,1,118,v]);
  const hash=createHash('sha256').update(data).digest('hex');
  const file={hash,size:data.length,parts:['part.bin']};
  assets[v]={data,hash,js:loader.replace('/*PUBLIC_ASSETS*/null',JSON.stringify({'nanhu.wasm':file}))};
}
const server=http.createServer((req,res)=>{
  const [,v,file]=req.url.split('/');
  if(!assets[v])return res.writeHead(404).end();
  res.setHeader('Cache-Control','no-store');
  if(!file)return res.writeHead(200,{'Content-Type':'text/html'}).end(
    '<div id="access" hidden><span></span><button>Retry</button></div><div id="message"></div><div id="preload"></div><script src="delivery.js"></script>');
  if(file==='delivery.js')return res.writeHead(200,{'Content-Type':'application/javascript'}).end(assets[v].js);
  requests.push(v+'/'+file);
  const bytes=assets[Number(v)===damaged?1:v].data;
  res.end(file==='part.bin'?gzipSync(bytes):bytes);
});
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin='http://127.0.0.1:'+server.address().port;
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge'});
  try{
    const ctx=await browser.newContext({serviceWorkers:'block'});
    const errors=[];
    const start=p=>p.evaluate(()=>nanhuDelivery.start(async response=>{
      const mod=await WebAssembly.compile(await response.arrayBuffer());
      loaded.push(new Uint8Array(WebAssembly.Module.customSections(mod,'v')[0])[0]);
    }));
    const open=async v=>{
      const p=await ctx.newPage();
      p.on('pageerror',e=>errors.push(e.message));
      await p.goto(origin+'/'+v+'/');
      await p.evaluate(()=>{window.loaded=[];window.edges=0;addEventListener('online',()=>edges++);});
      return p;
    };
    const check=async(p,v)=>{
      await p.waitForFunction(()=>loaded.length,null,{timeout:5000});
      assert.deepEqual(await p.evaluate(()=>loaded),[v]);
    };
    const state=p=>p.evaluate(async()=>{
      const store=await caches.open('nanhu-assets-v1');
      const versions=[];
      for(const request of await store.keys()){
        const data=await (await store.match(request)).arrayBuffer();
        const digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',data)),
          n=>n.toString(16).padStart(2,'0')).join('');
        if(!request.url.endsWith('/'+digest)) throw Error('cache key does not match content');
        versions.push(new Uint8Array(data).at(-1));
      }
      return [versions.sort(),localStorage.getItem('nanhu.settings.v1'),localStorage.getItem('nanhu.records.v1')];
    });
    const a=await open(1);
    await a.evaluate(()=>{localStorage.setItem('nanhu.settings.v1','65864');localStorage.setItem('nanhu.records.v1','[11,5900,8800]');});
    await start(a);await check(a,1);
    const b=await open(2);await start(b);await check(b,2);
    const saved=['65864','[11,5900,8800]'];
    assert.deepEqual(await state(a),[[1,2],...saved]);
    damaged=3;
    const c=await open(3);await start(c);
    await c.waitForSelector('#access button',{timeout:4000});
    assert.deepEqual(await state(c),[[1,2],...saved]);
    assert.deepEqual(await c.evaluate(()=>loaded),[]);
    damaged=0;
    await c.click('#access button');await check(c,3);
    assert.deepEqual(await state(c),[[2,3],...saved]);
    await check(a,1);await check(b,2);
    console.log('PASS bad new version rejected, prior two kept until verified replacement',await state(c));
    // Close a tab after successful verification but before Cache.put commits.
    // Neither the previous copies nor the saves may be evicted by this attempt.
    const interrupted=await open(4);
    await interrupted.evaluate(()=>{
      Cache.prototype.put=()=>new Promise(()=>{window.atCommit=true;});
    });
    await start(interrupted);
    await interrupted.waitForFunction(()=>window.atCommit);
    await interrupted.close({runBeforeUnload:false});
    assert.deepEqual(await state(c),[[2,3],...saved]);
    console.log('PASS page closed before Cache.put, previous versions and saves intact');
    const d=await open(4);
    const toggle=async offline=>{
      await ctx.setOffline(offline);
      await d.waitForFunction(v=>navigator.onLine!==v,offline);
    };
    await toggle(true);await start(d);
    await d.waitForSelector('#access button',{timeout:4000});
    await toggle(false);await check(d,4);
    for(let i=0;i<5;i++){await toggle(true);await toggle(false);}
    await check(d,4);
    assert.deepEqual(await state(d),[[3,4],...saved]);
    console.log('PASS startup reconnect plus five online/offline cycles; one initialization');
    // Deliver a delayed network failure after online fired, as may happen
    // when a page resumes from background during a connection change.
    const e=await open(5);
    await e.evaluate(()=>{
      const get=window.fetch;
      window.fetch=async(...args)=>{
        try{return await get(...args);}
        catch(err){
          if(String(args[0]).endsWith('.wasm'))await new Promise(r=>window.finishError=r);
          throw err;
        }
      };
    });
    await toggle(true);await start(e);
    await e.waitForFunction(()=>!!window.finishError);
    for(let i=0;i<3;i++){await toggle(false);await toggle(true);}
    await toggle(false);
    await e.waitForFunction(()=>edges===4);
    await e.evaluate(()=>finishError());
    await check(e,5);
    assert.equal(await e.locator('#access').isVisible(),false);
    assert.deepEqual(await state(e),[[4,5],...saved]);
    for(const [i,p] of [a,b,c,d,e].entries())await check(p,i+1);
    assert.equal(requests.filter(k=>k.startsWith('5/')).length,1);
    console.log('PASS four reconnects before delayed error; all five pages retain their own version',await state(e));
    // Several cold readers of the same update share a single verified transfer.
    await e.evaluate(async hash=>{
      const store=await caches.open('nanhu-assets-v1');
      const key=(await store.keys()).find(k=>k.url.endsWith('/'+hash));
      await store.put(key,new Response(new Uint8Array(13)));
    },assets[5].hash);
    const readers=await Promise.all([open(5),open(5),open(5)]);
    const count=requests.length;
    await Promise.all(readers.map(start));
    await Promise.all(readers.map(p=>check(p,5)));
    assert.deepEqual(requests.slice(count),['5/part.bin']);
    assert.deepEqual(await state(e),[[4,5],...saved]);
    assert.deepEqual(errors,[]);
    console.log('PASS three simultaneous readers repaired corrupt cache with one transfer');
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
