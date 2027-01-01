// One disposable origin and two real game pages. Synthetic timed records use
// the same storage bridge as the game. The photo badge is earned in-game.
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
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin='http://127.0.0.1:'+server.address().port;
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try{
    const ctx=await browser.newContext({viewport:{width:960,height:540},serviceWorkers:'block'});
    await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
    const errors=[];
    await ctx.addInitScript(()=>{
      const instantiate=WebAssembly.instantiate;
      window.qa={rates:[],writes:0,reads:[],events:0,history:[]};
      addEventListener('storage',e=>{
        qa.events++;
        if(e.key==='nanhu.settings.v1') qa.history.push([e.oldValue,e.newValue]);
      });
      const set=Storage.prototype.setItem;
      Storage.prototype.setItem=function(k,v){
        if(qa.block && (k==='nanhu.settings.v1'||k.startsWith('nanhu.settings.v1.pending.'))) throw new DOMException('test full','QuotaExceededError');
        return set.apply(this,arguments);
      };
      WebAssembly.instantiate=function(module,imports){
        const env=imports.env;
        qa.store=env.nanhu_store;
        qa.prefs=env.nanhu_preferences;
        for(const name of ['nanhu_record','nanhu_preferences','nanhu_fps']){
          const call=env[name];
          env[name]=(...args)=>{
            const result=call(...args);
            if(name==='nanhu_fps') qa.rates.push(args[0]);
            if(name==='nanhu_record' && args[0]<3) qa.reads[args[0]]=result;
            if(name==='nanhu_preferences' && args[0]>=0) qa.writes++;
            return result;
          };
        }
        return instantiate.apply(this,arguments);
      };
    });
    const wait=t=>new Promise(resolve=>setTimeout(resolve,t));
    const mode=(p,m)=>p.waitForFunction(m=>document.querySelector('canvas').dataset.mode===m,m,{timeout:30000});
    const keys=async(p,...list)=>{await p.bringToFront();for(const k of list){await p.keyboard.press(k,{delay:75});await wait(170);}};
    const down=n=>Array(n).fill('ArrowDown');
    const shot=async(p,name)=>{if(output){fs.mkdirSync(output,{recursive:true});await p.screenshot({path:path.join(output,name+'.png')});}};
    const check=async(p,label)=>{
      const state=await p.evaluate(([s,r])=>({settings:localStorage.getItem(s),records:localStorage.getItem(r),
        fps:qa.rates.at(-1),writes:qa.writes,reads:qa.reads,events:qa.events}),[settings,records]);
      console.log(label,JSON.stringify(state));return state;
    };
    const open=async()=>{
      const p=await ctx.newPage();p.on('pageerror',e=>errors.push(e.message));
      await p.goto(origin);await mode(p,'menu');await wait(300);
      await keys(p,...down(3),'Enter');return p;
    };
    const a=await open(),b=await open();
    await keys(a,...down(7),'ArrowRight');
    await b.bringToFront();await wait(700);
    const peer=await check(b,'B after A FPS');await shot(b,'sync');
    await keys(b,...down(4),'ArrowRight');
    await a.bringToFront();await wait(700);
    const merged=await check(a,'A after B sensitivity');
    await keys(a,'ArrowUp','ArrowUp','ArrowUp','ArrowRight');
    await wait(500);const live=await check(b,'A next sensitivity');
    await keys(b,'Escape','ArrowUp','ArrowUp','ArrowUp','Enter','Enter','Enter','Enter');
    await mode(b,'playing');
    await a.evaluate(()=>qa.store(1,6123,9750));await wait(440);
    for(let n=0;n<3;n++){await keys(b,'k');await wait(1200);await keys(b,'g');}
    await keys(b,'w','F2');await mode(b,'journal');await wait(450);
    const earned=await check(b,'B photo');await shot(b,'journal');
    await a.evaluate(()=>qa.store(3,6400,8900));await wait(650);
    const best=await check(b,'A stale times');
    await b.reload();await mode(b,'menu');await wait(300);
    const reload=await check(b,'reload');
    assert.deepEqual(errors,[]);
    assert.equal(peer.fps,78);
    assert.equal(merged.settings,'65896');
    assert.equal(live.settings,'65928');
    assert.equal(earned.records,'[9,6123,9750]');
    assert.equal(best.records,'[11,6123,8900]');
    assert.deepEqual(reload.reads,[11,6123,8900]);assert.equal(reload.fps,78);
    assert.equal(merged.writes,1);assert.equal(live.writes,1);
    console.log('PASS cross-tab sync, independent settings edits, badge union and best times');
    await Promise.all([a.evaluate(()=>qa.store(16,5900,0)),b.evaluate(()=>qa.store(32,0,8800))]);
    await wait(750);
    assert.equal((await check(b,'overlap')).records,'[59,5900,8800]');
    // A's pending sensitivity edit must survive a successful FPS edit in B.
    await a.evaluate(()=>qa.block=true);
    await keys(a,'ArrowRight');
    await keys(b,...down(3),'Enter',...down(7),'ArrowRight');
    await a.evaluate(()=>qa.block=false);
    await a.bringToFront();await wait(2900);
    const retried=await check(a,'retry after peer edit');
    assert.equal(retried.settings,String((2<<16)+(13<<5)+8));
    assert.equal(retried.fps,67);
    assert.deepEqual(errors,[]);
    console.log('PASS concurrent saves and retry across peer edits');
    // Interleave two bridge writes without waiting for a peer notification.
    const base=Number(retried.settings);
    await Promise.all([a.evaluate(n=>qa.prefs(n|8192),base),b.evaluate(n=>qa.prefs(n|1024),base)]);
    await wait(1100);
    const race=await check(b,'overlap settings');
    console.log('settings events',JSON.stringify(await Promise.all([a,b].map(p=>p.evaluate(()=>qa.history)))));
    assert.equal(race.settings,String(base|8192|1024));
    console.log('PASS simultaneous changes to distinct settings');
    let expected=Number(race.settings);
    for(let i=0;i<8;i++){
      await Promise.all([a.evaluate(n=>qa.prefs(qa.prefs(-1)^n),8192),
        b.evaluate(n=>qa.prefs(qa.prefs(-1)^n),1024)]);
      expected^=8192|1024;
      await wait(280);
      assert.equal(await a.evaluate(k=>localStorage.getItem(k),settings),String(expected),'overlap '+i);
    }
    assert.deepEqual(errors,[]);
    console.log('PASS eight repeated simultaneous changes');
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
