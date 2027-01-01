// Run against the local Standard build with a fresh context per fixture.
// Seed only the two synthetic keys. Game reads and writes use the actual WASM entry.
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
const cases=[
  // A bad lap must not drop a medal and a valid trial on the next save.
  {id:'partial',s:'4295033160',r:'[1,null,9750]',read:[0,1,0,9750],save:['65864','[9,0,9750]']},
  {id:'denied',s:'360',r:'[3,6123,9750]',read:[0,0,0,0],save:['65896','[11,6123,9750]']},
  {id:'missing',read:[0,0,0,0],save:['65864','[8,0,0]']},
  {id:'legacy',s:'33108',r:'[1,6123,9750]',read:[33108,1,6123,9750],save:['98644','[9,6123,9750]']},
  {id:'truncated',s:'328.9',r:'[1,6123,',read:[0,0,0,0]},
  {id:'shape',s:'-1',r:'{"badges":1}',read:[0,0,0,0]},
  {id:'range',s:'65537',r:'[64,6123,8640001]',read:[0,0,6123,0]}
];
async function run(browser,origin,test){
  const {id,s,r,read,save}=test;
  const localStorage=[];
  if(s!==undefined) localStorage.push({name:settings,value:s});
  if(r!==undefined) localStorage.push({name:records,value:r});
  const ctx=await browser.newContext({viewport:{width:1280,height:720},serviceWorkers:'block',
    storageState:{cookies:[],origins:[{origin,localStorage}]}});
  await ctx.route('**/*',route=>new URL(route.request().url()).origin===origin?route.continue():route.abort());
  const page=await ctx.newPage();
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(({id,settings,records})=>{
    const get=Storage.prototype.getItem,set=Storage.prototype.setItem;
    const qa=window.qa={read:[],writes:[],raw:()=>[get.call(localStorage,settings),get.call(localStorage,records)]};
    const first=!sessionStorage.getItem('tested');
    sessionStorage.setItem('tested','yes');
    qa.deny=first && id==='denied';
    qa.quota=first && id==='missing';
    Storage.prototype.getItem=function(k){
      if(qa.deny && (k===settings||k===records)) throw new DOMException('test denied','SecurityError');
      return get.apply(this,arguments);
    };
    Storage.prototype.setItem=function(k,v){
      if(qa.quota && (k===settings||k===records||k.startsWith(settings+'.pending.')||k.startsWith(records+'.pending.'))) throw new DOMException('test full','QuotaExceededError');
      return set.apply(this,arguments);
    };
    // Pass through real imports without changing calls, arguments or return values.
    const instantiate=WebAssembly.instantiate;
    WebAssembly.instantiate=function(module,imports){
      for(const name of ['nanhu_preferences','nanhu_record','nanhu_store']){
        const fn=imports.env[name];
        imports.env[name]=(...args)=>{
          const result=fn(...args);
          if(name==='nanhu_record') qa.read[1+args[0]]=result;
          else if(name==='nanhu_preferences' && args[0]<0) qa.read[0]=result;
          else qa.writes.push([name,args,result]);
          return result;
        };
      }
      return instantiate.apply(this,arguments);
    };
  },{id,settings,records});
  const wait=ms=>page.waitForTimeout(ms);
  const mode=m=>page.waitForFunction(m=>document.querySelector('canvas').dataset.mode===m,m,{timeout:25000});
  const keys=async(...list)=>{for(const k of list){await page.keyboard.press(k,{delay:65});await wait(155);}};
  const shot=async label=>{if(output){fs.mkdirSync(output,{recursive:true});await page.screenshot({path:path.join(output,id+'-'+label+'.png')});}};
  const state=()=>page.evaluate(()=>({read:qa.read,raw:qa.raw(),writes:qa.writes,
    warning:document.getElementById('record-warning').getBoundingClientRect().height>0}));
  const enter=async()=>{await keys('Enter','Enter','Enter','Enter');await mode('playing');};
  const options=()=>keys('ArrowDown','ArrowDown','ArrowDown','Enter');
  try{
    await page.goto(origin+'/');await mode('menu');await wait(350);
    const start=await state();
    console.log(id,'start',JSON.stringify(start));
    assert.deepEqual(start.raw,[s??null,r??null]);
    assert.deepEqual(start.writes,[]);
    if(save){
      await options();await shot('settings');
      await keys(...Array(7).fill('ArrowDown'),'ArrowRight');await wait(320);
      await shot('changed');
      await keys('Escape','ArrowUp','ArrowUp','ArrowUp');await enter();
      for(let n=0;n<3;n++){await keys('k');await wait(1150);await keys('g');}
      await wait(400);await keys('Escape');await mode('menu');
      const changed=await state();
      console.log(id,'changed',JSON.stringify(changed));
      await shot('paused');
      await page.evaluate(()=>{qa.deny=qa.quota=false;});
      if(['missing','denied'].includes(id)) await wait(2700);
      const saved=await state();
      console.log(id,'saved',JSON.stringify(saved));
      await page.reload();await mode('menu');await wait(280);
      const after=await state();
      console.log(id,'reloaded',JSON.stringify(after));
      await enter();await keys('F2');await mode('journal');await wait(250);await shot('journal');
      if(['missing','denied'].includes(id)){
        assert.deepEqual(changed.raw,start.raw);
        assert(changed.warning);
        for(const name of ['nanhu_store','nanhu_preferences'])assert(changed.writes.some(w=>w[0]===name && w[2]===0));
        assert(changed.writes.every(w=>w[2]===0));
      }
      assert(!saved.warning);
      assert.deepEqual(saved.raw,save);
      assert.deepEqual(after.read,[Number(save[0]),...JSON.parse(save[1])]);
      assert.deepEqual(after.writes,[]);
    }
    assert.deepEqual(start.read,read);
    assert.deepEqual(errors,[]);
    console.log('PASS',id);
  } finally {await ctx.close();}
}
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin='http://127.0.0.1:'+server.address().port;
  for(const id of process.argv.slice(3)) assert(cases.some(test=>test.id===id),'Unknown scenario '+id);
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try{
    for(const test of cases){
      if(process.argv.length>3 && !process.argv.slice(3).includes(test.id))continue;
      try{await run(browser,origin,test);}
      catch(e){console.error(test.id,e.message);process.exitCode=1;}
    }
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
