'use strict';
// Only the initial presentation DOM/CSS and delivery presentation prefix.
// No real loader, browser game, network, mode transitions or GPU.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {chromium}=require('playwright');
function source(dir) {
  const html=fs.readFileSync(path.join(dir,'index.html'),'utf8');
  const delivery=fs.readFileSync(path.join(dir,'delivery.js'),'utf8');
  const a=html.indexOf('<style>'),b=html.indexOf('#fps{',a);
  const c=html.indexOf('<div id="message"><div id="boot"'),d=html.indexOf('<div id="fps"',c);
  const e=delivery.indexOf('  const phase ='),f=delivery.indexOf('  const files = /*PUBLIC_ASSETS*/null;',e);
  assert(a>=0&&b>a&&c>b&&d>c&&e>=0&&f>e,'expected isolated startup presentation boundaries');
  const css=html.slice(a+7,b),boot=html.slice(c,d),prefix=delivery.slice(e,f);
  assert(!/(?:fetch\(|WebAssembly|XMLHttpRequest|WebSocket|navigator\.sendBeacon)/.test(prefix));
  assert(!boot.includes('id="pad"'));
  return {css,boot,prefix};
}
const current=source(path.join(__dirname,'../web'));
const old=process.argv[2]?source(process.argv[2]):null;
(async()=>{
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',
    args:['--disable-gpu','--mute-audio','--disable-background-networking','--host-resolver-rules=MAP * ~NOTFOUND']});
  let blocked=0;
  async function restrictedContext(touch=false) {
    const ctx=await browser.newContext({serviceWorkers:'block',reducedMotion:'reduce',hasTouch:touch,isMobile:touch});
    await ctx.route('**/*',r=>{blocked++;return r.abort();});
    assert.equal(typeof ctx.routeWebSocket,'function');
    await ctx.routeWebSocket('**/*',ws=>{blocked++;ws.close();});
    return ctx;
  }
  async function pageFor(ctx,src,viewport,{vars=true,enlarge=false,fallbackObserver=false,touch=false}={}) {
    const page=await ctx.newPage();await page.setViewportSize(viewport);
    const errors=[];page.on('pageerror',e=>errors.push(e.message));
    const stage='#stage{position:fixed;inset:0;'+(touch?'touch-action:none;overflow:hidden;':'')+
      (vars?'--top:0px;--right:0px;--bottom:0px;--left:0px;':'')+'}';
    await page.setContent('<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><style>'+
      src.css+stage+'</style><main id="stage"><canvas tabindex="0" id="glcanvas"></canvas>'+src.boot+'</main></html>');
    if(enlarge){
      await page.addStyleTag({content:'#loading{font-size:28px!important}#signature small{font-size:22px!important}'});
    }
    await page.addScriptTag({content:`
      window.syntheticHidden=false;
      Object.defineProperty(document,'hidden',{configurable:true,get:()=>window.syntheticHidden});
      window.timerTicks=0;const nativeSet=window.setInterval.bind(window);
      window.setInterval=(fn,ms)=>nativeSet(()=>{timerTicks++;fn();},ms);
      window.clicks=0;document.getElementById('glcanvas').addEventListener('click',()=>clicks++);
      `+(fallbackObserver?'window.ResizeObserver=undefined;':'')+'(()=>{'+src.prefix+'})();'});
    if(enlarge)await page.evaluate(()=>nanhuBoot('正在准备普通公开资源，请稍候',100,'正在读取资源 17.3 MB / 17.3 MB · 23.4 MB/s'));
    await page.waitForTimeout(100);
    return {page,errors};
  }
  async function rects(page) {
    return page.evaluate(()=>{
      const r=x=>{const b=x.getBoundingClientRect();return [b.left,b.top,b.width,b.height];};
      const text=x=>{const n=[...x.childNodes].find(n=>n.nodeType===3&&n.textContent.trim());const range=document.createRange();range.selectNodeContents(n);return r(range);};
      const h=document.querySelector('#signature h1'),small=document.querySelector('#signature small');
      return {title:text(h),badge:r(h.querySelector('b')),subtitle:text(small),
        phase:r(document.getElementById('phase')),amount:r(document.getElementById('amount')),
        rail:r(document.getElementById('rail')),step:r(document.getElementById('step'))};
    });
  }
  async function geometry(page) {
    return page.evaluate(()=>{
      const b=document.querySelector('#boot'),s=document.querySelector('#signature'),l=document.querySelector('#loading');
      const br=b.getBoundingClientRect(),sr=s.getBoundingClientRect(),lr=l.getBoundingClientRect();
      return {width:br.width,height:br.height,scrollHeight:b.scrollHeight,clientHeight:b.clientHeight,
        scrollWidth:b.scrollWidth,clientWidth:b.clientWidth,scrollTop:b.scrollTop,signatureBottom:sr.bottom,
        loadingTop:lr.top,loadingBottom:lr.bottom,pointer:getComputedStyle(b).pointerEvents,
        scroll:b.hasAttribute('data-scroll'),tab:b.getAttribute('tabindex')};
    });
  }
  async function finish(row){assert.deepEqual(row.errors,[]);await row.page.close();}
  try{
    const ctx=await restrictedContext();
    // 1. Safe-area fallback when the external style variables are absent.
    const fallback=await pageFor(ctx,current,{width:844,height:390},{vars:false});
    const available=await geometry(fallback.page);assert.equal(available.width,844);assert.equal(available.height,390);await finish(fallback);
    let baselineFallback=null;
    if(old){const row=await pageFor(ctx,old,{width:844,height:390},{vars:false});baselineFallback=await geometry(row.page);assert.equal(baselineFallback.width,0);assert.equal(baselineFallback.height,0);await finish(row);}
    console.log('PASS safe area fallback',JSON.stringify({baseline:baselineFallback,current:available}));

    // Normal viewport title and progress rectangles are preserved. No
    // pointer or keyboard interception in a non-overflowing startup.
    const positions=[];
    for(const viewport of [{width:1280,height:720},{width:844,height:390},{width:568,height:320}]) {
      const row=await pageFor(ctx,current,viewport);const g=await geometry(row.page);
      assert(!g.scroll&&g.tab===null&&g.pointer==='none');
      const now=await rects(row.page);
      await row.page.mouse.click(viewport.width/2,viewport.height/2);
      assert.equal(await row.page.evaluate(()=>clicks),1);
      let maxDifference=null;
      if(old){
        const previous=await pageFor(ctx,old,viewport);const before=await rects(previous.page);
        maxDifference=Math.max(...Object.keys(now).flatMap(key=>now[key].map((n,i)=>Math.abs(n-before[key][i]))));
        assert(maxDifference<=1,JSON.stringify({viewport,maxDifference,now,before}));await finish(previous);
      }
      positions.push({viewport,maxDifference,pointer:g.pointer});await finish(row);
    }
    console.log('PASS unchanged normal presentation and click target',JSON.stringify(positions));

    // 2. Stress the actual layout with text enlargement, not game state.
    // Real scrolling in the isolated DOM; no real device/route claim.
    const stress=[];
    for(const viewport of [{width:320,height:180},{width:568,height:320},{width:320,height:568}]){
      const row=await pageFor(ctx,current,viewport,{enlarge:true,fallbackObserver:viewport.width===320});
      const before=await geometry(row.page);
      assert(before.loadingTop>=before.signatureBottom-0.5);
      assert(before.scrollWidth<=before.clientWidth+1);
      if(before.scrollHeight>before.clientHeight+1){
        assert(before.scroll&&before.tab==='0'&&before.pointer==='auto');
        await row.page.mouse.move(viewport.width/2,viewport.height/2);
        await row.page.mouse.wheel(0,1200);await row.page.waitForTimeout(150);
        const bottom=await geometry(row.page);
        assert(bottom.scrollTop>0&&bottom.loadingBottom<=viewport.height+1);
        await row.page.locator('#boot').focus();await row.page.keyboard.press('Home');await row.page.waitForTimeout(150);
        assert((await geometry(row.page)).scrollTop<bottom.scrollTop);
        await row.page.keyboard.press('End');await row.page.waitForTimeout(150);
        assert((await geometry(row.page)).scrollTop>0);
        // The same DOM must release scrolling when no longer needed; this
        // includes the fallback observer path on the narrow profile.
        await row.page.setViewportSize({width:1280,height:720});
        await row.page.waitForFunction(()=>!document.querySelector('#boot').hasAttribute('data-scroll'));
        const roomy=await geometry(row.page);
        assert(roomy.scrollHeight<=roomy.clientHeight+1&&roomy.pointer==='none'&&roomy.tab===null);
        await row.page.mouse.click(640,360);
        assert.equal(await row.page.evaluate(()=>clicks),1);
        await row.page.setViewportSize(viewport);
        await row.page.waitForFunction(()=>document.querySelector('#boot').hasAttribute('data-scroll'));
        // A synthetic first data-mode attribute represents the end of the
        // presentation only. The real application/control code is absent.
        await row.page.evaluate(()=>document.querySelector('#glcanvas').dataset.mode='menu');
        await row.page.waitForTimeout(80);
        const stopped=await geometry(row.page);assert(!stopped.scroll&&stopped.tab===null&&stopped.pointer==='none');
        await row.page.mouse.click(viewport.width/2,viewport.height/2);assert.equal(await row.page.evaluate(()=>clicks),2);
      }
      let base=null;
      if(old){
        const previous=await pageFor(ctx,old,viewport,{enlarge:true});base=await geometry(previous.page);await finish(previous);
      }
      stress.push({viewport,baseline:base,current:before});await finish(row);
    }
    assert(stress.slice(0,2).every(x=>x.current.scroll));
    if(old)assert(stress.slice(0,2).every(x=>x.baseline.loadingTop<x.baseline.signatureBottom));
    console.log('PASS enlarged/tiny presentation flow and wheel/keyboard scroll',JSON.stringify(stress));
    const touchCtx=await restrictedContext(true);
    const touch=await pageFor(touchCtx,current,{width:568,height:320},{enlarge:true,touch:true});
    assert((await geometry(touch.page)).scroll);
    const session=await touchCtx.newCDPSession(touch.page);
    await session.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:260,y:255}]});
    for(let i=0;i<7;i++){
      await session.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:260,y:255-28*(i+1)}]});
      await touch.page.waitForTimeout(22);
    }
    await session.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
    await touch.page.waitForTimeout(220);const touchScroll=await geometry(touch.page);
    assert(touchScroll.scrollTop>0,JSON.stringify(touchScroll));
    await touch.page.evaluate(()=>document.querySelector('#glcanvas').dataset.mode='menu');
    await touch.page.waitForFunction(()=>!document.querySelector('#boot').hasAttribute('data-scroll'));
    const touchReleased=await geometry(touch.page);assert.equal(touchReleased.pointer,'none');assert.equal(touchReleased.tab,null);
    await touch.page.touchscreen.tap(260,180);assert.equal(await touch.page.evaluate(()=>clicks),1);
    await finish(touch);await touchCtx.close();
    console.log('PASS emulated touch scroll and release',touchScroll.scrollTop);
    const detachedPart=await pageFor(ctx,current,{width:320,height:180},{enlarge:true});
    assert((await geometry(detachedPart.page)).scroll);
    await detachedPart.page.evaluate(()=>document.getElementById('elapsed').remove());
    await detachedPart.page.waitForFunction(()=>!document.querySelector('#boot').hasAttribute('data-scroll'));
    const releasedPart=await geometry(detachedPart.page);assert.equal(releasedPart.pointer,'none');assert.equal(releasedPart.tab,null);
    const ticksAfterRemoval=await detachedPart.page.evaluate(()=>timerTicks);
    await detachedPart.page.waitForTimeout(450);assert.equal(await detachedPart.page.evaluate(()=>timerTicks),ticksAfterRemoval);
    await detachedPart.page.mouse.click(160,90);assert.equal(await detachedPart.page.evaluate(()=>clicks),1);
    await finish(detachedPart);console.log('PASS detached display element releases scroll interaction and clock');

    // 3. Real mutation observer: 50 repeated same visible values.
    async function mutations(src) {
      const row=await pageFor(ctx,src,{width:844,height:390});
      const result=await row.page.evaluate(async()=>{
        const watched=new Set(['phase','step','amount','rail','fill']);
        const records=[];const observer=new MutationObserver(rs=>records.push(...rs.filter(r=>watched.has(r.target.id||r.target.parentElement?.id))));
        observer.observe(document.querySelector('#boot'),{subtree:true,childList:true,attributes:true,characterData:true});
        nanhuBoot('ordinary loading',25.1,'ordinary progress');
        await Promise.resolve();records.length=0;
        for(let i=0;i<50;i++)nanhuBoot('ordinary loading',25.1,'ordinary progress');
        await Promise.resolve();
        const counts={};for(const r of records){const id=r.target.id||r.target.parentElement?.id;counts[id]=(counts[id]||0)+1;}
        records.length=0;nanhuBoot('retry ordinary resource',4,'new detail');await Promise.resolve();
        const changed={phase:document.getElementById('phase').textContent,step:document.getElementById('step').textContent,
          amount:document.getElementById('amount').textContent,rail:document.getElementById('rail').getAttribute('aria-valuenow'),
          fill:document.getElementById('fill').style.width};
        observer.disconnect();return {counts,changed};
      });await finish(row);return result;
    }
    const m=await mutations(current);assert.deepEqual(m.counts,{});
    assert.deepEqual(m.changed,{phase:'retry ordinary resource',step:'new detail',amount:'4%',rail:'4',fill:'4%'});
    const mOld=old?await mutations(old):null;
    if(old)assert(Object.values(mOld.counts).reduce((a,b)=>a+b,0)>=150);
    console.log('PASS same value mutation avoidance, real fallback value changes preserved',JSON.stringify({baseline:mOld,current:m}));

    // 4. Actual timer callbacks, with an explicitly synthetic visibility event.
    async function clocks(src) {
      const row=await pageFor(ctx,src,{width:844,height:390});const p=row.page;
      await p.waitForTimeout(450);
      const get=()=>p.evaluate(()=>({ticks:timerTicks,elapsed:parseFloat(document.getElementById('elapsed').textContent),wall:performance.now()/1000}));
      const before=await get();
      await p.evaluate(()=>{syntheticHidden=true;document.dispatchEvent(new Event('visibilitychange'));});
      await p.waitForTimeout(750);const hidden=await get();
      await p.evaluate(()=>{syntheticHidden=false;document.dispatchEvent(new Event('visibilitychange'));});
      await p.waitForTimeout(300);const after=await get();
      await p.evaluate(()=>document.getElementById('boot').remove());
      await p.waitForTimeout(50);const detach=await p.evaluate(()=>timerTicks);
      await p.waitForTimeout(450);const later=await p.evaluate(()=>timerTicks);
      await finish(row);return {before,hidden,after,hiddenTicks:hidden.ticks-before.ticks,detach,later};
    }
    const timer=await clocks(current);assert.equal(timer.hiddenTicks,0);
    assert.equal(timer.hidden.elapsed,timer.before.elapsed);
    assert(timer.after.elapsed>timer.before.elapsed+0.7&&Math.abs(timer.after.wall-timer.after.elapsed)<0.25);
    assert.equal(timer.detach,timer.later);
    const timerOld=old?await clocks(old):null;if(old)assert(timerOld.hiddenTicks>=2);
    console.log('PASS synthetic hidden visibility suspends actual timer, resumes wall time, detach stops',JSON.stringify({baseline:timerOld,current:timer}));

    // 5. The real Chromium accessibility tree sees current progress detail.
    async function accessibility(src){
      const row=await pageFor(ctx,src,{width:844,height:390});
      await row.page.evaluate(()=>nanhuBoot('ordinary loading',25,'ordinary detail text'));
      const cdp=await ctx.newCDPSession(row.page);const {nodes}=await cdp.send('Accessibility.getFullAXTree');
      const bar=nodes.find(n=>n.role?.value==='progressbar');const result={name:bar?.name?.value,description:bar?.description?.value??null,value:bar?.value?.value};
      await finish(row);return result;
    }
    const ax=await accessibility(current);assert.equal(ax.description,'ordinary detail text');assert.equal(ax.value,25);assert(ax.name);
    const axOld=old?await accessibility(old):null;if(old)assert.equal(axOld.description,null);
    console.log('PASS progress detail relationship in accessibility tree',JSON.stringify({baseline:axOld,current:ax}));
    assert.equal(blocked,0);await ctx.close();console.log('PASS five isolated startup presentation checks; zero network attempts');
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
