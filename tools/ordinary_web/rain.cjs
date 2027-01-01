// Actual local ordinary movement evidence only. No real map coordinates,
// state injection, recorded media mediaRequests:stats.media, or PCM recording retained.
const assert=require('node:assert/strict');
const {fixture}=require('./fixture.cjs');
const {server,route,launch,check,stats}=fixture('rain');
function instrument(){
 window.surfaceQA={tag:null,events:[]};
 const instantiate=WebAssembly.instantiate;
 WebAssembly.instantiate=function(mod,imports){
  for(const [name,kind] of [['nanhu_thump','contact'],['nanhu_roaming_foley','roam'],['nanhu_ambient_play','ambient']]){
   const fn=imports.env[name];if(!fn)continue;
   imports.env[name]=function(ptr,count,rate,...rest){
    const row={tag:surfaceQA.tag,kind,count,rate,at:performance.now(),mode:document.querySelector('#glcanvas')?.dataset.mode};
    if(kind==='contact'||kind==='roam'){
     try{const d=new Float32Array(wasm_memory.buffer,ptr,count);let peak=0,sum=0,high=0,sign=2166136261,first=-1,last=-1,prev=0;
      for(let i=0;i<d.length;i++){const v=d[i];if(v!==0){if(first<0)first=i;last=i;}peak=Math.max(peak,Math.abs(v));sum+=v*v;high+=(v-prev)*(v-prev);prev=v;sign=Math.imul(sign^(v>0?1:v<0?2:0),16777619)>>>0;}
      Object.assign(row,{peak,rms:Math.sqrt(sum/count),differenceEnergy:high/count,first,last,sign});
     }catch(e){row.summaryError=e.name;}
    }
    surfaceQA.events.push(row);return fn.apply(this,[ptr,count,rate,...rest]);
   };
  }
  return instantiate.apply(this,arguments);
 };
}
(async()=>{await new Promise(r=>server.listen(0,'127.0.0.1',r));let b;try{
 const origin='http://127.0.0.1:'+server.address().port;
 b=await launch();
 const ctx=await b.newContext({viewport:{width:1280,height:720},serviceWorkers:'block'});
 await route(ctx,origin);
 try{
 const p=await ctx.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));await p.addInitScript(instrument);p.setDefaultTimeout(25000);
 const wait=ms=>p.waitForTimeout(ms),mode=m=>p.waitForSelector('#glcanvas[data-mode="'+m+'"]');
 const menu=async y=>{await p.mouse.click(193,y);await wait(270);};
 const tag=t=>p.evaluate(t=>surfaceQA.tag=t,t);
 const events=()=>p.evaluate(()=>surfaceQA.events);
 const move=async(t,key,ms)=>{await tag(t);await p.keyboard.down(key);await wait(ms);await p.keyboard.up(key);await wait(250);};
 const jump=async t=>{await tag(t);await p.keyboard.press('Space',{delay:40});await wait(1150);};
 const chooseWeather=async(kind)=>{
  for(let i=0;i<4;i++){
   let n=(await events()).length;await tag('weather-'+kind);await p.keyboard.press('F8',{delay:35});
   await p.waitForFunction(n=>surfaceQA.events.slice(n).some(x=>x.kind==='ambient'),n,{timeout:9000});
   let ev=(await events()).slice(n).find(x=>x.kind==='ambient');if(ev.count===kind)return true;
  }return false;
 };
 await p.goto(origin);await p.waitForSelector('#glcanvas[data-menu-page=title]');for(const y of[309,245,601])await menu(y);await mode('playing');
 const clear=await chooseWeather(23040);assert(clear,'ordinary clear/leaves context not reached');
 await move('dry-step','w',1100);await jump('dry-landing');
 const rain=await chooseWeather(28800);assert(rain,'ordinary rain context not reached');
 await move('rain-step','w',1100);await jump('rain-landing');
 const all=await events();assert.deepEqual(errors,[]);assert.equal(stats.media,0);check();
 const grouping={};for(const e of all){if(e.kind==='contact')grouping[e.tag]=(grouping[e.tag]||[]).concat({count:e.count,peak:e.peak,rms:e.rms,high:e.differenceEnergy,sign:e.sign});}
 for(const name of ['dry-step','dry-landing','rain-step','rain-landing']) {
  const group=grouping[name]||[];assert(group.length>0,name+' missing contact');
  assert(group.some(x=>name.endsWith('landing')?x.count===2760:x.count!==2760),name+' wrong contact kind');
  assert(group.every(x=>x.count>0&&x.peak>0&&x.peak<=1&&Number.isFinite(x.rms)),name+' invalid PCM');
 }
 const result={ordinaryRealUi:true,clearProof:clear,rainProof:rain,mediaRequests:stats.media,errors,contactGroups:grouping,events:all};
  console.log('DETAIL',JSON.stringify(result));
 console.log(JSON.stringify({clear,rain,contactCounts:Object.fromEntries(Object.entries(grouping).map(([k,v])=>[k,v.map(x=>x.count)])),mediaRequests:stats.media,errors},null,2));
 }finally{await ctx.close();}
}finally{if(b)await b.close();await new Promise(r=>server.close(r));}})().catch(e=>{console.error(e);process.exitCode=1;});
