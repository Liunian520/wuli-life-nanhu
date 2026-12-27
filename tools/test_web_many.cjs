// Same origin, four isolated Standard pages. Use the real WASM storage imports
// for synthetic saves, and CDP breakpoints to close pages inside setItem.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path'),http=require('node:http');
const root=path.resolve(__dirname,'../web'),output=process.argv[2];
const mime={html:'text/html',js:'application/javascript',wasm:'application/wasm',css:'text/css'};
const server=http.createServer((req,res)=>{
  const name=new URL(req.url,'http://localhost').pathname.slice(1)||'index.html';
  const type=mime[path.extname(name).slice(1)];
  if(name.endsWith('.mp3')) return res.writeHead(204).end();
  if(!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name))) return res.writeHead(404).end();
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'});
  fs.createReadStream(path.join(root,name)).pipe(res);
});
const settings='nanhu.settings.v1',records='nanhu.records.v1';
const base=(3<<16)+328;
const flags=[1024,8192,16384,32768];
const all=flags.reduce((a,b)=>a|b,0);
const wait=ms=>new Promise(resolve=>setTimeout(resolve,ms));
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin='http://127.0.0.1:'+server.address().port;
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try{
    const ctx=await browser.newContext({viewport:{width:640,height:360},serviceWorkers:'block',
      storageState:{cookies:[],origins:[{origin,localStorage:[{name:settings,value:String(base)},{name:records,value:'[0,0,0]'}]}]}});
    await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
    const errors=[];
    await ctx.addInitScript(({settings,records,noLocks})=>{
      if(noLocks)Object.defineProperty(navigator,'locks',{value:undefined});
      const instantiate=WebAssembly.instantiate;
      window.qa={};
      WebAssembly.instantiate=function(mod,imports){
        const env=imports.env;
        Object.assign(qa,{prefs:env.nanhu_preferences,store:env.nanhu_store,read:env.nanhu_record});
        // Observe actual reads by the game independently of the test writes.
        qa.seen=[null,[]];
        env.nanhu_preferences=value=>{
          const result=qa.prefs(value);
          if(value<0)qa.seen[0]=result;
          return result;
        };
        env.nanhu_record=i=>qa.seen[1][i]=qa.read(i);
        return instantiate.apply(this,arguments);
      };
      const set=Storage.prototype.setItem;
      Storage.prototype.setItem=function(k,v){
        if(qa.blockPrimary && (k===settings || k===records)) {
          qa.denials++;
          throw new DOMException('test primary full','QuotaExceededError');
        }
        if(qa.interrupt===k && qa.before)debugger;
        const result=set.apply(this,arguments);
        if(qa.interrupt && !qa.before && (k.startsWith(qa.interrupt+'.pending.') ||
          (k===qa.interrupt && !qa.staged))) {
          qa.staged=true;
          debugger;
        }
        return result;
      };
      qa.inspect=()=>[Number(localStorage.getItem(settings)),JSON.parse(localStorage.getItem(records))];
    },{settings,records,noLocks:process.argv.includes('--no-locks')});
    const open=async()=>{
      const p=await ctx.newPage();
      p.on('pageerror',e=>errors.push(e.message));
      await p.goto(origin);
      await p.waitForSelector('#glcanvas[data-mode="menu"]',{timeout:45000});
      await wait(240);
      return p;
    };
    const read=p=>p.evaluate(()=>qa.inspect());
    const confirmRead=async(p,expected)=>{
      await p.waitForFunction(v=>JSON.stringify(qa.seen)===JSON.stringify(v),expected,{timeout:6000});
    };
    const pages=[];
    for(let i=0;i<4;i++) pages.push(await open());
    console.log('Web Locks available',await pages[0].evaluate(()=>!!navigator.locks));
    const rows=[[1,6200,0],[2,6000,9000],[4,0,8700],[8,6150,8900]];
    const writes=await Promise.all(pages.map((p,i)=>p.evaluate(row=>qa.store(...row),rows[i])));
    await wait(1200);
    const row=await read(pages[0]);
    console.log('concurrent records',writes,row);
    const results=[];
    for(let n=0;n<10;n++){
      const start=await read(pages[0]);
      const values=await Promise.all(pages.map((p,i)=>p.evaluate(mask=>{
        const word=qa.prefs(-1);
        return [word,qa.prefs(word^mask)];
      },flags[i])));
      await wait(480);
      const expected=start[0]^all;
      const states=await Promise.all(pages.map(read));
      const ok=states.every(s=>s[0]===expected);
      results.push(ok);
      console.log('round',n,JSON.stringify(values),'expected',expected,'observed',states.map(s=>s[0]),ok);
    }
    console.log('distinct settings',results.filter(Boolean).length,'/10');
    await Promise.all(pages.map(p=>confirmRead(p,[base,[15,6000,8700]])));
    console.log('PASS actual WASM readback in all four tabs');
    // Halt the renderer after localStorage accepted each edit, before the
    // bridge returns or any tab can reconcile subsequent storage events.
    const previous=await read(pages[0]);
    const sessions=await Promise.all(pages.map(async p=>{
      const c=await ctx.newCDPSession(p);
      await c.send('Debugger.enable');
      return c;
    }));
    const paused=sessions.map(c=>new Promise(resolve=>c.once('Debugger.paused',resolve)));
    const saving=pages.map((p,i)=>p.evaluate(({settings,mask})=>{
      qa.interrupt=settings;
      return qa.prefs(qa.prefs(-1)^mask);
    },{settings,mask:flags[i]}).catch(()=>null));
    await Promise.race([Promise.all(paused),wait(6500).then(()=>{throw Error('not all writers paused');})]);
    console.log('four writers paused after first durable write');
    await Promise.all(sessions.map(c=>c.send('Debugger.resume',{terminateOnResume:true})));
    await Promise.all(pages.map(p=>p.close({runBeforeUnload:false})));
    await Promise.all(saving);
    const fresh=await open();
    await wait(700);
    const after=await read(fresh);
    console.log('cold reopen after close',after,'expected',previous[0]^all);
    await confirmRead(fresh,after);
    const c=await ctx.newCDPSession(fresh);await c.send('Debugger.enable');
    const hit=new Promise(resolve=>c.once('Debugger.paused',resolve));
    const save=fresh.evaluate(records=>{
      qa.before=true;qa.interrupt=records;return qa.store(16,5700,0);
    },records).catch(()=>null);
    await Promise.race([hit,wait(5500).then(()=>{throw Error('record write did not pause');})]);
    await c.send('Debugger.resume',{terminateOnResume:true});
    await fresh.close({runBeforeUnload:false});await save;
    const recovery=await open();await wait(750);
    const final=await read(recovery);
    console.log('record write interrupted before primary write, then reopened',final);
    await confirmRead(recovery,final);
    assert.deepEqual(row[1],[15,6000,8700]);
    assert(results.every(Boolean));
    assert.equal(after[0],previous[0]^all);
    assert.deepEqual(after[1],[15,6000,8700]);
    assert.deepEqual(final,[after[0],[31,5700,8700]]);
    assert.deepEqual(await recovery.evaluate(()=>Object.keys(localStorage).filter(k=>k.includes('.pending.'))),[]);
    console.log('PASS four writers, repeated concurrent edits and close recovery');
    // A persisted edit is recoverable even if the primary write is delayed.
    // Change the same field twice while the primary is stale.
    const staged=await recovery.evaluate(()=>{
      qa.blockPrimary=true;qa.denials=0;
      const word=qa.prefs(-1)&~31;
      return [qa.prefs(word|12),qa.prefs(word|7),qa.store(32,6100,8500)];
    });
    assert.deepEqual(staged,[1,1,1]);
    await recovery.waitForFunction(()=>qa.denials>=2);
    const warning=recovery.locator('#record-warning');
    await warning.waitFor({state:'visible',timeout:2000});
    assert.match(await warning.innerText(),/重试/);
    assert.deepEqual(await read(recovery),final);
    assert.equal(await recovery.evaluate(()=>Object.keys(localStorage).filter(k=>k.includes('.pending.')).length),3);
    await recovery.evaluate(()=>qa.blockPrimary=false);
    await recovery.waitForFunction(()=>!Object.keys(localStorage).some(k=>k.includes('.pending.')),null,{timeout:6000});
    await warning.waitFor({state:'hidden',timeout:2000});
    const expected=[(final[0]&~31)|7,[63,5700,8500]];
    assert.deepEqual(await read(recovery),expected);
    await recovery.reload();
    await recovery.waitForSelector('#glcanvas[data-mode="menu"]',{timeout:45000});
    assert.deepEqual(await read(recovery),expected);
    await confirmRead(recovery,expected);
    assert.deepEqual(errors,[]);
    console.log('PASS failed primary writes, ordered retry and reload',expected);
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
