'use strict';
// Actual browser audio nodes, synthetic isolated ordinary ABI only, no game or media files.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {chromium}=require('playwright');
const file=process.argv[2]||path.join(__dirname,'../web/controls.js');
const fixed=process.argv[3]!=='--old';
const source=fs.readFileSync(file,'utf8');
const a=source.indexOf('const paperSources = new Set()'),b=source.indexOf('function stopMotor()',a);
const c=source.indexOf('const roamingLengths = new Set('),end='env.nanhu_roaming_silence = () => stopRoamingFoley();';
const d=source.indexOf(end,c);assert(a>=0&&b>a&&c>b&&d>c);
const bankCode=source.slice(a,b),bridge=source.slice(c,d+end.length);
const fixture=bankCode+'\n'+bridge+'\n';
(async()=>{
 const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',
  args:['--mute-audio','--disable-gpu','--disable-background-networking','--host-resolver-rules=MAP * ~NOTFOUND']});
 try {
  const ctx=await browser.newContext({serviceWorkers:'block'});let blocked=0;await ctx.route('**/*',r=>{blocked++;return r.abort();});
  assert.equal(typeof ctx.routeWebSocket,'function');await ctx.routeWebSocket('**/*',ws=>{blocked++;ws.close();});
  const page=await ctx.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.setContent('<button id="boot">Start isolated original-noise fixture</button>');
  await page.addScriptTag({content:`
    let mode=1,foreground=true;
    const env={},wasm_memory={buffer:new ArrayBuffer(40000)};
    const active=()=>foreground;const effects=new AudioContext();
    let tag='',rows=[];
    function sound(_ptr,count,rate) {
      const node=effects.createBufferSource(),buffer=effects.createBuffer(1,count,rate);
      const data=buffer.getChannelData(0);
      for(let i=1;i<count-1;i++)data[i]=(i%3===0?1:-1)*0.002;
      node.buffer=buffer;
      const row={tag,count,stops:0,disconnects:0,ended:false};rows.push(row);
      const stop=node.stop.bind(node),disconnect=node.disconnect.bind(node);
      node.stop=(...args)=>{row.stops++;return stop(...args);};
      node.disconnect=(...args)=>{row.disconnects++;return disconnect(...args);};
      node.addEventListener('ended',()=>row.ended=true);
      return node;
    }
    document.querySelector('#boot').onclick=()=>effects.resume();
    `+fixture});
  await page.locator('#boot').click();await page.waitForFunction(()=>effects.state==='running');
  const initial=await page.evaluate(()=>{
    tag='normal-four';for(let i=0;i<4;i++)env.nanhu_roaming_foley(4,7200,24000);
    tag='rain-one';env.nanhu_roaming_foley(4,2640,24000);
    tag='rain-dropped';for(let i=0;i<3;i++)env.nanhu_roaming_foley(4,1920,24000);
    const before={normal:roamingSources.size,rain:typeof rainContactSources==='undefined'?0:rainContactSources.size,
      rows:rows.map(x=>({...x}))};
    tag='normal-fifth';env.nanhu_roaming_foley(4,7200,24000);
    const after={normal:roamingSources.size,rain:typeof rainContactSources==='undefined'?0:rainContactSources.size,
      rows:rows.map(x=>({...x}))};
    env.nanhu_roaming_silence();
    return {before,after};
  });
  assert.equal(initial.before.normal,4);assert.equal(initial.after.normal,4);
  assert.equal(initial.before.rain,fixed?1:0);assert.equal(initial.after.rain,fixed?1:0);
  assert.equal(initial.before.rows.filter(x=>x.tag==='rain-one').length,fixed?1:0);
  assert.equal(initial.before.rows.filter(x=>x.tag==='rain-dropped').length,0);
  assert(initial.before.rows.filter(x=>x.tag==='normal-four').every(x=>x.stops===0));
  assert.equal(initial.after.rows.filter(x=>x.tag==='normal-four'&&x.stops===1).length,1);
  assert(initial.after.rows.filter(x=>x.tag==='rain-one').every(x=>x.stops===0));
  const stopped=await page.evaluate(()=>rows.map(x=>({...x})));
  assert(stopped.every(x=>x.stops===1&&x.disconnects===1));
  await page.evaluate(()=>{
    tag='invalid';env.nanhu_roaming_foley(-4,1920,24000);env.nanhu_roaming_foley(3,1920,24000);
    env.nanhu_roaming_foley(39996,2640,24000);env.nanhu_roaming_foley(4,1921,24000);
    env.nanhu_roaming_foley(4,1920,22050);mode=5;env.nanhu_roaming_foley(4,1920,24000);
    mode=1;foreground=false;env.nanhu_roaming_foley(4,1920,24000);foreground=true;
    tag='natural';env.nanhu_roaming_foley(4,1920,24000);
  });
  await page.waitForTimeout(260);
  const natural=await page.evaluate(()=>({invalid:rows.filter(x=>x.tag==='invalid'),natural:rows.filter(x=>x.tag==='natural'),
   rain:typeof rainContactSources==='undefined'?0:rainContactSources.size}));
  assert.equal(natural.invalid.length,0);assert.equal(natural.rain,0);
  assert.equal(natural.natural.length,fixed?1:0);
  if(fixed){assert(natural.natural[0].ended);assert.equal(natural.natural[0].stops,0);assert.equal(natural.natural[0].disconnects,1);}
  const second=await page.evaluate(()=>{
    tag='fresh';env.nanhu_roaming_foley(4,2640,24000);env.nanhu_roaming_silence();
    return rows.filter(x=>x.tag==='fresh');
  });
  assert.equal(second.length,fixed?1:0);assert(second.every(x=>x.stops===1&&x.disconnects===1));
  assert.equal(blocked,0);assert.deepEqual(errors,[]);
  console.log(JSON.stringify({syntheticOrdinaryABI:true,realWebAudio:true,fixed,
    normalCapacity:initial.before.normal,rainCapacity:initial.before.rain,
    droppedRainStarts:0,normalEvictionsAfterFifth:1,allOwnStopped:stopped.length,
    invalidStarts:natural.invalid.length,natural:natural.natural,fresh:second,blocked,errors}));
  await ctx.close();
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
