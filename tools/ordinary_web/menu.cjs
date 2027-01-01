// Local, isolated, actual ordinary title/pause UI. Rendered media is muted;
// recorded music requests and every non-local network request are blocked.
// Invoke through tools/test_ordinary_web.cjs.
const assert=require('node:assert/strict');
const {fixture}=require('./fixture.cjs');
const {server,route,launch,check,stats,installOrdinaryWitness,requireOrdinary}=fixture('menu');
async function run(browser,origin,caseInfo){
 const {id,width,height,touch,calm=true}=caseInfo, setting=328+(calm?8192:0);
 const ctx=await browser.newContext({viewport:{width,height},isMobile:touch,hasTouch:touch,serviceWorkers:'block',
  storageState:{cookies:[],origins:[{origin,localStorage:[{name:'nanhu.settings.v1',value:String(setting)}]}]}});
 await route(ctx,origin);
 const p=await ctx.newPage(),errors=[];await installOrdinaryWitness(p);
 p.on('pageerror',e=>errors.push(e.message));p.on('console',m=>{if(/GL_INVALID|already deleted texture|geometry\(\) exceeded max drawcall/i.test(m.text()))errors.push(m.text());});
 await p.addInitScript(()=>{
  window.menuQA={settingsRead:null,lost:0};
  window.addEventListener('webglcontextlost',()=>menuQA.lost++,true);
  const original=WebAssembly.instantiate;
  WebAssembly.instantiate=function(mod,imports){
   const old=imports.env.nanhu_preferences;
   if(old)imports.env.nanhu_preferences=function(...args){const val=old.apply(this,args);if(args[0]<0)menuQA.settingsRead=val;return val;};
   return original.apply(this,arguments);
  };
 });
 p.setDefaultTimeout(25000);
 const wait=(ms=350)=>p.waitForTimeout(ms),mode=m=>p.waitForSelector('#glcanvas[data-mode="'+m+'"]');
 const canvas=p.locator('#glcanvas'),shots=[];
 const testState=()=>p.evaluate(()=>{const e=document.querySelector('#glcanvas'),r=e.getBoundingClientRect();return {mode:e.dataset.mode,page:e.dataset.menuPage,backing:[e.width,e.height],css:[r.width,r.height],focus:document.hasFocus(),qa:menuQA};});
 const shot=async label=>{let state=await testState();const image=await canvas.screenshot();assert(image.length>1000);
  shots.push({label,...state,sha256:require('node:crypto').createHash('sha256').update(image).digest('hex')});};
 const clickMenu=async(pageWidth,y)=>{
  const b=await canvas.boundingBox();assert(b&&b.width>0&&b.height>0);
  // Touch portrait deliberately rotates the stage 90 degrees. Use its actual
  // existing position transform, not the unrotated bounding rectangle.
  const rotated=touch&&b.height>b.width,w=rotated?b.height:b.width,h=rotated?b.width:b.height;
  const scale=Math.min(h/720,w/(pageWidth+80));
  const originX=Math.min(w*.076,128*scale),originY=(h-720*scale)*.5;
  const lx=originX+96*scale,ly=originY+y*scale;
  const x=rotated?b.x+b.width-ly:b.x+lx,cy=rotated?b.y+lx:b.y+ly;
  if(touch)await p.touchscreen.tap(x,cy);else await p.mouse.click(x,cy);await wait(250);
 };
 const tap=async sel=>{let b=await p.locator(sel).boundingBox();assert(b&&b.width>0,sel);await p.touchscreen.tap(b.x+b.width/2,b.y+b.height/2);await wait();};
 const key=async k=>{await p.keyboard.press(k,{delay:55});await wait();};
 const pause=()=>touch?tap('#play [data-code="Escape"]'):key('Escape');
 const map=()=>touch?tap('#play .map-button[data-code="KeyM"]'):key('m');
 const closeMap=()=>touch?tap('#panels [data-code="Escape"]'):key('m');
 try{
  await p.goto(origin);await p.waitForSelector('#glcanvas[data-menu-page=title]');await wait(1000);
  assert.equal((await testState()).qa.settingsRead,setting,'synthetic isolated preferences not active');
  await shot('title-first');await wait(calm?400:1000);await shot('title-repeat');
  if(!calm){
   assert.notEqual(shots[0].sha256,shots[1].sha256,'animated title not changing');
   const result={...caseInfo,setting,shots,errors,mediaRequests:stats.media,mode:'moving-title-only'};
   assert.deepEqual(errors,[]);assert.equal((await testState()).qa.lost,0);
  console.log('DETAIL',JSON.stringify(result));console.log('PASS dynamic title rendered twice',id);return;
  }
  // Actual visible menu interaction only, with original layout transforms.
  await clickMenu(480,309);await mode('menu');
  await clickMenu(600,245);await mode('menu');
  await clickMenu(600,601);await mode('playing');await requireOrdinary(p);await wait(350);
  await map();await mode('map');await closeMap();await mode('playing');
  await pause();await mode('menu');await wait(850);await shot('pause-first');await wait(400);await shot('pause-repeat');
  // Change dimensions in this same UI instance, then restore original key.
  let alt=touch?(width>height?{width:390,height:844}:{width:844,height:390}):{width:1024,height:640};
  await p.setViewportSize(alt);await wait(700);await mode('menu');await shot('pause-resized');
  await clickMenu(480,330);await mode('playing');await pause();await mode('menu');await wait(650);await shot('pause-resized-reopened');
  await p.setViewportSize({width,height});await wait(700);await mode('menu');await shot('pause-restored');
  await clickMenu(480,330);await mode('playing');await wait(200);
  await pause();await mode('menu');await wait(800);await shot('pause-reopened');
  await clickMenu(480,330);await mode('playing');
  assert.deepEqual(errors,[]);assert.equal((await testState()).qa.lost,0);
  const result={...caseInfo,setting,shots,errors,mediaRequests:stats.media,normalMenuAndMapHit:true,resizeResumeHit:true};
  console.log('DETAIL',JSON.stringify(result));console.log('PASS',id,JSON.stringify(shots.map(x=>[x.label,x.page,x.backing,x.css])));
 }finally{await ctx.close();}
}
(async()=>{await new Promise(r=>server.listen(0,'127.0.0.1',r));let b;
 try{
  const origin='http://127.0.0.1:'+server.address().port;
  b=await launch();
  for(const c of [{id:'desktop',width:1280,height:720,touch:false},{id:'landscape-touch',width:844,height:390,touch:true},{id:'portrait-touch',width:320,height:568,touch:true},{id:'dynamic-desktop',width:1280,height:720,touch:false,calm:false}])await run(b,origin,c);
  check();
 }finally{if(b)await b.close();await new Promise(r=>server.close(r));}
})().catch(e=>{console.error(e);process.exitCode=1;});
