// Loopback only. Retain the browser HTTP cache (Playwright routing disables it).
// Use the real local WASM with the delivery manifest injected in memory.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path'),http=require('node:http');
const root=path.resolve(__dirname,'../web'),output=process.argv[2];
const mime={html:'text/html',js:'application/javascript',wasm:'application/wasm',css:'text/css'};

const {createHash}=require('node:crypto'),{gzipSync}=require('node:zlib');
const wasm=fs.readFileSync(path.join(root,'nanhu.wasm'));
const hash=createHash('sha256').update(wasm).digest('hex');
const packed=gzipSync(wasm),stride=Math.ceil(packed.length/3);
const parts=Array.from({length:3},(_,i)=>'part'+i+'.bin');
const manifest={'nanhu.wasm':{hash,size:wasm.length,parts}};
const loader=fs.readFileSync(path.join(root,'delivery.js'),'utf8')
  .replace('/*PUBLIC_ASSETS*/null',JSON.stringify(manifest));
const downloads=[];
let damage=false;
const server=http.createServer((req,res)=>{
  const name=new URL(req.url,'http://localhost').pathname.slice(1)||'index.html';
  res.setHeader('Content-Security-Policy',"default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:");
  res.setHeader('Cache-Control','no-store');
  if(parts.includes(name)||name==='nanhu.wasm'){
    downloads.push(name);
    res.setHeader('Cache-Control','public, max-age=86400, immutable');
    const i=parts.indexOf(name);
    const data=i<0?wasm:packed.subarray(i*stride,(i+1)*stride);
    if(damage && (i===0 || (i<0 && damage===true))) {const copy=Buffer.from(data);copy[0]^=1;return res.end(copy);}
    return res.end(data);
  }
  if(name.endsWith('.mp3')) return res.writeHead(204).end();
  const type=mime[path.extname(name).slice(1)];
  if(!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name)))return res.writeHead(404).end();
  res.setHeader('Content-Type',type);
  if(name==='delivery.js')return res.end(loader);
  fs.createReadStream(path.join(root,name)).pipe(res);
});
async function test(browser,origin,scenario){
  const ctx=await browser.newContext({serviceWorkers:'block',viewport:{width:960,height:540}});
  const p=await ctx.newPage(),errors=[],failed=[];
  p.on('pageerror',e=>errors.push(e.message));
  p.on('requestfailed',r=>{if(r.url().startsWith(origin))failed.push(r.failure().errorText);});
  const status=()=>p.evaluate(()=>[document.querySelector('canvas').dataset.mode,document.querySelector('#access').innerText]);
  const menu=()=>p.waitForSelector('#glcanvas[data-mode="menu"]',{timeout:17000});
  const button=p.locator('#access button');
  const shot=async label=>{if(output){fs.mkdirSync(output,{recursive:true});await p.screenshot({path:path.join(output,scenario+'-'+label+'.png')});}};
  const cache=async corrupt=>p.evaluate(async corrupt=>{
    const store=await caches.open('nanhu-assets-v1');
    const key=(await store.keys()).find(k=>k.url.includes('/nanhu.wasm/'));
    const bytes=new Uint8Array(await (await store.match(key)).arrayBuffer());
    if(corrupt){bytes[bytes.length-1]^=1;await store.put(key,new Response(bytes));}
    return Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),n=>n.toString(16).padStart(2,'0')).join('');
  },corrupt);
  downloads.length=0;damage=scenario==='poison';
  try{
    if(scenario==='offline')await p.addInitScript(()=>{
      const original=Cache.prototype.match;
      Cache.prototype.match=async function(...args){
        Cache.prototype.match=original;
        await new Promise(resolve=>window.continueLookup=resolve);
        return original.apply(this,args);
      };
    });
    if(scenario==='quota'){
      // Block optional cache, staging and final commit independently. No real disk pressure.
      await p.addInitScript(()=>{
        Object.defineProperty(navigator,'locks',{value:undefined});
        const settings='nanhu.settings.v1',records='nanhu.records.v1';
        const qa=window.qa={starts:0,cacheFailures:0,denied:0,seen:[null,[]]};
        qa.raw=()=>[Number(localStorage.getItem(settings)),JSON.parse(localStorage.getItem(records))];
        if(!sessionStorage.seeded){
          sessionStorage.seeded='yes';
          localStorage.setItem(settings,'328');
          localStorage.setItem(records,'[3,6100,9600]');
          Cache.prototype.put=async function(){
            qa.cacheFailures++;
            throw new DOMException('test cache full','QuotaExceededError');
          };
        }
        const set=Storage.prototype.setItem;
        Storage.prototype.setItem=function(key,value){
          if(qa.block==='stage' && key.includes('.pending.') ||
              qa.block==='commit' && (key===records || key.startsWith(settings+'.guard.'))){
            qa.denied++;
            throw new DOMException('test local quota','QuotaExceededError');
          }
          return set.apply(this,arguments);
        };
        const instantiate=WebAssembly.instantiate;
        WebAssembly.instantiate=function(mod,imports){
          const e=imports.env;
          qa.starts++;
          qa.save=e.nanhu_store;qa.prefs=e.nanhu_preferences;
          const read=e.nanhu_record;
          e.nanhu_record=i=>qa.seen[1][i]=read(i);
          e.nanhu_preferences=v=>{const n=qa.prefs(v);if(v<0)qa.seen[0]=n;return n;};
          return instantiate.apply(this,arguments);
        };
      });
      const warning=p.locator('#record-warning');
      const previous=[328,[3,6100,9600]],expected=[65864,[7,6100,8900]];
      await p.goto(origin);await menu();
      assert.deepEqual(await p.evaluate(()=>[!!navigator.locks,qa.cacheFailures,qa.starts,qa.seen]),[false,1,1,previous]);
      assert.equal(await warning.isVisible(),false);
      console.log('quota: cache refused, one initialization, existing save readable');
      const write=block=>p.evaluate(b=>{
        qa.block=b;qa.denied=0;
        return [qa.prefs(65864),qa.save(4,6500,8900)];
      },block);
      assert.deepEqual(await write('stage'),[0,0]);
      assert.deepEqual(await p.evaluate(()=>qa.raw()),previous);
      assert(await warning.isVisible());
      console.log('quota: staging rejected',await warning.innerText());
      assert.deepEqual(await write('commit'),[1,1]);
      await p.waitForFunction(()=>qa.denied>=2,null,{timeout:3500});
      await p.waitForTimeout(150);
      const visible=await warning.isVisible(),hint=visible?await warning.innerText():'';
      console.log('quota: commit failures',await p.evaluate(()=>[qa.denied,qa.raw()]),'visible',visible,hint);
      await shot('commit');
      // Accept the shared checkpoint but keep the primary write blocked
      // across a timed retry; no additional game start or early all-clear.
      const denials=await p.evaluate(()=>qa.denied);
      await p.waitForFunction(n=>qa.denied>n,denials,{timeout:4500});
      assert(await warning.isVisible());
      assert.deepEqual(await p.evaluate(()=>qa.raw()),previous);
      await p.evaluate(()=>qa.block=null);
      await p.waitForFunction(s=>JSON.stringify(qa.seen)===JSON.stringify(s),expected,{timeout:6000});
      assert.deepEqual(await p.evaluate(()=>[qa.raw(),qa.starts,Object.keys(localStorage).filter(k=>k.includes('.pending.'))]),[expected,1,[]]);
      assert.equal(await warning.isVisible(),false);
      await p.reload();await menu();
      assert.deepEqual(await p.evaluate(()=>[qa.seen,qa.starts]),[expected,1]);
      assert.equal(await cache(false),hash);
      console.log('quota: recovered and reloaded',expected);
      assert(visible && /重试/.test(hint),'missing retry warning for pending changes');
    }else if(scenario==='warm'){
      const other=await ctx.newPage();
      other.on('pageerror',e=>errors.push(e.message));
      await Promise.all([p.goto(origin),other.goto(origin)]);
      await Promise.all([menu(),other.waitForSelector('#glcanvas[data-mode="menu"]')]);
      await other.close();
      assert.equal(await cache(false),hash);
      assert.deepEqual([...downloads].sort(),parts);
      console.log('two cold tabs',downloads.splice(0));
      await p.reload();await menu();assert.deepEqual(downloads,[]);
      console.log('warm reload, zero WASM transfers');
      assert.notEqual(await cache(true),hash);
      // Force a bad edge chunk as well as a corrupt Cache Storage entry.
      const cdp=await ctx.newCDPSession(p);await cdp.send('Network.clearBrowserCache');
      damage='part';
      await p.reload();await menu();
      assert(downloads.includes('nanhu.wasm'));
    }else{
      await p.goto(origin);
      if(scenario==='offline'){
        await p.waitForFunction(()=>!!window.continueLookup);
        await ctx.setOffline(true);await p.evaluate(()=>window.continueLookup());
      }
      await button.waitFor({timeout:10000});
      console.log(scenario,'failure',await status(),downloads.splice(0),failed);
      await shot('failure');
      assert(!await p.locator('#message').isVisible(),'loader text showing through the error panel');
      assert.equal((await status())[0],undefined);
      damage=false;
      if(scenario==='offline'){
        assert(failed.some(s=>s.includes('INTERNET_DISCONNECTED')));
        await ctx.setOffline(false);
      }else await button.click();
      await menu();
      if(scenario==='poison')assert.deepEqual(downloads,['nanhu.wasm']);
    }
    console.log(scenario,'recovered',downloads,await cache(false));
    assert.equal(await cache(false),hash);
    assert.deepEqual(errors,[]);
    await shot('menu');
    console.log('PASS',scenario);
  }catch(e){console.error(scenario,e.message,downloads,await status());process.exitCode=1;}
  finally{await ctx.close();}
}
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try{for(const label of ['warm','poison','offline','quota']){
    if(process.argv.includes('--quota-only')&&label!=='quota')continue;
    await test(browser,'http://127.0.0.1:'+server.address().port,label);
  }}
  finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
