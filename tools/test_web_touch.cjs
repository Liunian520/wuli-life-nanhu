// Local Standard, Playwright Edge mobile emulation. CDP owns all touch contacts.
// Use the standalone game and a separate same-origin frame for genuine window blur.
const assert = require('node:assert/strict');
const {chromium} = require('playwright');
const path = require('node:path');
const fs = require('node:fs');
const http = require('node:http');
const root = path.resolve(__dirname,'../web');
const output = process.argv[2];
const mime = {html:'text/html',css:'text/css',js:'application/javascript',wasm:'application/wasm'};
const server = http.createServer((req,res)=>{
  const name = new URL(req.url,'http://localhost').pathname.slice(1) || 'index.html';
  if(name==='host') return res.writeHead(200,{'Content-Type':'text/html'}).end(
    '<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><body style="margin:0"><iframe style="display:block;border:none;width:844px;height:390px" src="/"></iframe><button id="outside">Outside</button>');
  if(name.endsWith('.mp3')) return res.writeHead(204).end();
  const type=mime[path.extname(name).slice(1)];
  if(!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name))) return res.writeHead(404).end();
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'});
  fs.createReadStream(path.join(root,name)).pipe(res);
});

function observe(){
  const events=window.qa=[];
  // Measure the buffers actually started by Web Audio, including when
  // Chromium has its physical output muted for this test.
  window.footQA=[];
  const play=AudioBufferSourceNode.prototype.start;
  AudioBufferSourceNode.prototype.start=function(){
    const buffer=this.buffer;
    if(buffer && !this.loop && buffer.sampleRate===24000){
      const samples=buffer.getChannelData(0);
      let peak=0;
      for(const x of samples) peak=Math.max(peak,Math.abs(x));
      window.footQA.push({duration:buffer.duration,peak,state:this.context.state});
    }
    return play.apply(this,arguments);
  };
  for(const type of ['pointerdown','pointerup','pointercancel','lostpointercapture','blur','focus','keydown','keyup']){
    window.addEventListener(type,e=>{
      if((type==='blur'||type==='focus') && e.target!==window) return;
      events.push({type,id:e.pointerId,kind:e.pointerType,code:e.code,trusted:e.isTrusted,
        target:e.target===window?'window':e.target.closest?.('button,#stick,canvas')?.id});
    },true);
  }
  // Observe only the actual perspective matrices submitted to WebGL.
  const proto=WebGLRenderingContext.prototype, original=proto.uniformMatrix4fv;
  proto.uniformMatrix4fv=function(loc,transpose,v){
    if(v[3] || v[7] || v[11]) window.viewQA=Array.from(v);
    return original.apply(this,arguments);
  };
}
async function run(browser,origin,host){
  const ctx=await browser.newContext({viewport:host?{width:844,height:440}:{width:390,height:844},
    deviceScaleFactor:2,isMobile:true,hasTouch:true,serviceWorkers:'block'});
  await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
  const page=await ctx.newPage();
  const cdp=await ctx.newCDPSession(page);
  const errors=[];
  page.on('pageerror',e=>{errors.push(e.message);console.log(e.stack);});
  await page.addInitScript(observe);
  const wait=t=>page.waitForTimeout(t);
  const shot=async name=>{if(output){fs.mkdirSync(output,{recursive:true});await page.screenshot({path:path.join(output,name+'.png'),scale:'css'});}};
  try {
    await page.goto(origin+(host?'/host':'/'));
    const game=host?page.frames().find(f=>f.parentFrame()):page.mainFrame();
    const mode=m=>game.waitForFunction(m=>document.querySelector('canvas').dataset.mode===m,m,{timeout:10000});
    const events=()=>game.evaluate(()=>qa);
    const input=async(type,...touchPoints)=>{
      await cdp.send('Input.dispatchTouchEvent',{type,touchPoints});
      await wait(75);
    };
    const start=(...pts)=>input('touchStart',...pts);
    const move=(...pts)=>input('touchMove',...pts);
    const end=(...pts)=>input('touchEnd',...pts);
    const center=async selector=>{
      const b=await game.locator(selector).boundingBox();
      assert(b && b.width>0 && b.height>0,selector);
      return {x:b.x+b.width/2,y:b.y+b.height/2};
    };
    const tap=async selector=>{
      const {x,y}=await center(selector);
      await page.touchscreen.tap(x,y);await wait(320);
    };
    const size=()=>game.evaluate(()=>[innerWidth,innerHeight]);
    const at=([w,h],x,y,id)=>w<h?{id,x:w-y,y:x}:{id,x,y};
    const menuPoint=(dims,y,id)=>{
      const s=Math.min(...dims)/720;
      return at(dims,Math.min(Math.max(...dims)*.076,128*s)+96*s,y*s,id);
    };
    const menu=async y=>{
      const pt=menuPoint(await size(),y);
      await page.touchscreen.tap(pt.x,pt.y);await wait(360);
    };
    const view=()=>game.evaluate(()=>window.viewQA);
    const delta=(x,y,n=16)=>Math.max(...x.slice(0,n).map((v,i)=>Math.abs(v-y[i])));
    const idle=async label=>{
      await wait(480);
      const a=await view();await wait(450);
      const drift=delta(a,await view());
      const state=await game.evaluate(()=>({stick:document.querySelector('#stick div').style.transform,
        active:document.querySelectorAll('#pad .active').length,mode:document.querySelector('canvas').dataset.mode}));
      console.log(label,'idle',drift,JSON.stringify(state));
      assert.equal(state.mode,'playing');
      assert(drift<0.001 && !state.active && !state.stick);
    };
    const stick=async()=>{
      const [w,h]=await size();
      const b=await game.locator('#stick').boundingBox();
      const mid={id:1,...await center('#stick')};
      const up={...mid};
      if(w<h) up.x+=b.width*.26; else up.y-=b.height*.26;
      await start(mid);await move(up);await wait(230);
      assert(await game.locator('#stick').evaluate(e=>e.classList.contains('active')));
      return up;
    };
    const dual=async releaseStick=>{
      const dims=await size();
      const look=x=>at(dims,x*Math.max(...dims),.43*Math.min(...dims),2);
      const initial=await view();
      const up=await stick();
      const walking=await view();
      await start(up,look(.56));await move(up,look(.61));await wait(240);
      const both=await view();
      await end(releaseStick?up:look(.61));await wait(250);
      assert.equal(await game.locator('#stick').evaluate(e=>e.classList.contains('active')),!releaseStick);
      const single=await view();
      if(releaseStick) await move(look(.67));
      await wait(380);
      const last=await view();
      await end();
      const steps=[delta(initial,walking),delta(walking,both,12),delta(single,last),delta(single,last,12)];
      console.log('dual',dims,releaseStick?'look remains':'walk remains',steps);
      assert(steps[0]>.1 && steps[1]>.01 && steps[2]>.1);
      assert(releaseStick?steps[3]>.01:steps[3]<.001);
      await idle('dual');
    };
    const checkLayout=async label=>{
      const layout=await game.evaluate(()=>{
        const rect=s=>document.querySelector(s).getBoundingClientRect();
        const controls=[...document.querySelectorAll('#play button,#stick')].filter(b=>b.getClientRects().length);
        return {size:[innerWidth,innerHeight],canvas:[rect('canvas').width,rect('canvas').height],
          controls:controls.length,miss:controls.filter(el=>{
            const r=el.getBoundingClientRect();
            return !el.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
          }).map(el=>el.id||el.dataset.code)};
      });
      console.log('layout',label,JSON.stringify(layout));
      await shot(label);
      assert(layout.controls>=9 && !layout.miss.length);
      assert(layout.canvas.every((v,i)=>Math.abs(v-layout.size[i])<2));
      await tap('#play [data-code="F2"]');await mode('journal');
      await tap('#panels [data-code="Escape"]');await mode('playing');
      await tap('#play [data-code="Escape"]');await mode('menu');
      await menu(330);await mode('playing');await wait(300);
    };
    await mode('menu');await wait(280);
    // Use real touch events in the rotated canvas and in the landscape frame.
    // The DOM back/fullscreen toolbar must not cover the canvas save button.
    const dressPoint=async (x,y,title=false)=>{
      const dims=await size(),w=Math.max(...dims),h=Math.min(...dims);
      const s=title?h/720:Math.min(w/1120,h/720);
      const left=title?Math.min(w*.076,128*s):(w-1120*s)/2;
      return at(dims,left+x*s,(h-720*s)/2+y*s,1);
    };
    const dress=async (...args)=>{
      const pos=await dressPoint(...args);
      await page.touchscreen.tap(pos.x,pos.y);await wait(330);
    };
    const pageId=()=>game.locator('#glcanvas').getAttribute('data-menu-page');
    const look=()=>game.evaluate(()=>localStorage.getItem('nanhu.look.v1'));
    // The former title shortcut must not bypass mode selection.
    await dress(387,309,true);
    assert.equal(await pageId(),'title');
    const beginRoam=async()=>{
      for(const y of [309,245,601]) await menu(y);
      assert.equal(await pageId(),'fitting');
    };
    const backMenu=()=>tap('#menu-tools [data-code="Escape"]');
    await beginRoam();
    assert.equal(await game.locator('#menu-tools').isVisible(),false);
    await dress(1051,253); // next hairstyle, automatic head shot
    await dress(685,313);  // hair pigment
    await dress(957,185);  // apparel
    await dress(1051,253);
    const initialLook=await look();
    await dress(1051,493);  // turn to the bag
    await start(await dressPoint(410,50)); await wait(360);
    await shot(host?'outfit-original':'outfit-original-portrait');
    await end(); await wait(300);
    await shot(host?'outfit-draft':'outfit-draft-portrait');
    assert.equal(await look(),initialLook);
    await dress(725,553);   // frame the shoes
    await dress(570,632);   // reset the entire draft
    await dress(215,50);    // undo reset
    await dress(302,50);    // redo reset
    await dress(215,50);    // undo reset before saving
    await dress(978,632);
    await mode('playing');await wait(450);
    const equipped=await look();
    // v1 slots: hair 1, pigment 1, top 1, bag 1, shoes 2.
    assert.equal(+equipped,0x40000000+1+8+38400+18432000+2*73728000);
    const toTitle=async()=>{
      await tap('#play [data-code="Escape"]');await mode('menu');
      await menu(446);
      const ok=await dressPoint(330,438,true);
      await page.touchscreen.tap(ok.x,ok.y);await wait(360);
      assert.equal(await pageId(),'title');
    };
    await toTitle();
    await beginRoam();
    await dress(570,632); // preview the default without committing
    await dress(742,632);
    assert.equal(await pageId(),'panel');
    assert.equal(await look(),equipped);
    await backMenu();await backMenu();
    assert.equal(await pageId(),'title');
    // Probe the actual touch bridge and hit areas in one frame so the game
    // cannot advance between pickup, mount and dismount messages.
    const bays=await game.evaluate(()=>{
      const touch=window.nanhuTouch, action=document.querySelector('#action'), ride=document.querySelector('#ride');
      const hit=el=>{
        const r=el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
      };
      const checks=[];
      touch.mode(1);
      const dive=document.querySelector('#dive'),up=document.querySelector('#jump');
      for(const flags of [0,64,96,112]){
        touch.state(flags);touch.state(-13);
        checks.push(hit(dive) && hit(up) && dive.dataset.code==='KeyJ' && up.textContent==='上浮');
        touch.state(-14);
        checks.push(!dive.getClientRects().length && up.textContent==='跳跃');
      }
      for(const flags of [64,96,112]){
        touch.state(-11);touch.state(flags);
        checks.push(!action.getClientRects().length);
        touch.state(-10);touch.state(flags);
        checks.push(action.dataset.code==='KeyG' && action.textContent==='骑车' && hit(action));
        touch.state(-11);touch.state(flags|1);
        checks.push(ride.dataset.code==='KeyF' && ride.textContent==='下车' && hit(ride));
      }
      touch.state(0);
      checks.push(action.textContent==='互动');
      // The game draws its own cards and camera tabs. Only pause should
      // remain over the canvas while building, even at a bicycle rack.
      touch.state(-10);touch.state(112);touch.mode(7);
      const pause=document.querySelector('#panels [data-code="Escape"]');
      checks.push(pause.textContent==='暂停' && hit(pause));
      checks.push([...document.querySelectorAll('#pad button')].every(b=>b===pause || !b.getClientRects().length));
      touch.mode(2);
      checks.push(pause.textContent==='返回' && hit(pause));
      touch.mode(5);touch.state(-1);
      return checks;
    });
    assert(bays.every(Boolean),JSON.stringify(bays));
    // The touch help overlay belongs to Settings > Guide, including when paused.
    const tips=game.locator('#tips');
    const checkGuide=async y=>{
      assert(!await tips.isVisible());
      await menu(y);await menu(600);
      await tap('#tips');await tap('#dismiss');
      await backMenu();assert(!await tips.isVisible());
      await backMenu();
    };
    await checkGuide(465);
    await menu(361);
    const dims=await size(),w=Math.max(...dims),h=Math.min(...dims);
    const scale=Math.min((w-28)/846,(h-26)/534,1.28);
    const bookTap=async(x,y)=>{
      const pt=at(dims,w/2+(x-423)*scale,h/2+(y-267)*scale);
      await page.touchscreen.tap(pt.x,pt.y);await wait(360);
    };
    const guide=game.locator('canvas[data-workshop-guide]');
    const workshop=game.locator('canvas[data-menu-page="workshop"]');
    await workshop.waitFor();
    await bookTap(592,35); // Campus challenges
    await bookTap(132,272); // Timed campus tour
    await bookTap(570,430); // Choose mode
    await game.locator('canvas[data-menu-page="panel"]').waitFor();
    await menu(245);await menu(601);
    assert.equal(await pageId(),'fitting');
    await dress(742,632); // back to the selected route's notice
    await backMenu();await backMenu();await workshop.waitFor();
    await backMenu();await workshop.waitFor(); // Back to packs, not the title.
    await bookTap(226,33);await guide.waitFor();
    await bookTap(304,32);
    // Check both destinations without contacting GitHub or submitting anything.
    const links=[];
    await ctx.route('https://github.com/**',r=>{
      links.push(r.request().url());
      return r.fulfill({status:200,contentType:'text/html',body:'fixture'});
    });
    const link=at(dims,w/2+240*scale,h/2+162*scale,82);
    await start(link);await wait(280);await input('touchCancel');await wait(300);
    assert.deepEqual(links,[]);
    for(const dest of ['issues/new?template=workshop.yml','tree/main/workshop']){
      await start(link);await wait(280);
      assert.equal(links.length,0);
      const opened=ctx.waitForEvent('page',{timeout:5000});
      await end(link);
      const popup=await opened;await popup.waitForLoadState();
      assert.deepEqual(links.splice(0),['https://github.com/Liunian520/wuli-life-nanhu/'+dest]);
      await popup.close();await page.bringToFront();await wait(380);
      await bookTap(503,37);
    }
    await backMenu();assert.equal(await guide.count(),0);
    await bookTap(700,35);
    assert(await game.locator('#pad.title').count());
    await menu(361);await bookTap(430,35);await bookTap(570,430);
    assert.equal(await pageId(),'fitting');
    await dress(742,632); await workshop.waitFor();
    await bookTap(570,430); await dress(978,632);
    await mode('playing');await wait(360);
    await tap('#play [data-code="F2"]');await mode('journal');
    await bookTap(226,33);await guide.waitFor();
    assert(!await game.locator('#panels [data-code="Backspace"]').isVisible());
    await tap('#panels [data-code="Escape"]');await mode('journal');
    assert.equal(await guide.count(),0);
    await bookTap(570,430);await mode('playing');await wait(360);
    await tap('#play [data-code="Escape"]');await mode('menu');
    await checkGuide(388);
    await menu(446); // Return to title, then exercise the normal new-game flow.
    const ok=at(dims,Math.min(w*.076,128*h/720)+330*h/720,438*h/720);
    await page.touchscreen.tap(ok.x,ok.y);await wait(360);
    assert(await game.locator('#pad.title').count());
    await beginRoam();await dress(978,632);
    await mode('playing');await wait(450);
    await game.evaluate(()=>{window.footQA.length=0;});
    await tap('#jump');
    await game.waitForFunction(()=>window.footQA.length>=2,null,{timeout:6000});
    await wait(300);
    const jump=await game.evaluate(()=>window.footQA.splice(0));
    console.log('touch jump and landing',jump);
    assert.equal(jump.length,2);
    assert(jump[1].duration>jump[0].duration);
    assert(jump.every(x=>x.state==='running' && x.peak>0 && x.peak<1));
    if(host){
      await stick();
      // Independent mouse input switches focus without lifting the touch.
      await page.mouse.click(26,401);await wait(380);
      console.log('blur',await page.evaluate(()=>document.activeElement.id),JSON.stringify((await events()).slice(-6)));
      assert.equal(await page.evaluate(()=>document.activeElement.id),'outside');
      assert(!await game.evaluate(()=>document.hasFocus()));
      const log=await events();
      const blur=log.findLastIndex(e=>e.type==='blur' && e.trusted);
      assert(blur>=0 && log.slice(blur+1).some(e=>e.type==='keyup' && e.code==='KeyW'));
      await mode('menu');
      await end();
      await menu(330);await mode('playing');
      await idle('blur');
      const before=await view();
      await stick();assert(delta(before,await view())>.1);
      await end();await idle('new stick');
    } else {
      await checkLayout('portrait');
      await dual(true);await dual(false);
      assert(await game.evaluate(()=>window.footQA.filter(x=>x.peak>0 && x.duration<0.30).length>=2));
      // The workshop link test already exercised a separate single-finger cancel.
      const beforeCancel=(await events()).length;
      const up=await stick();await start(up,{id:2,x:204,y:520});
      await input('touchCancel');
      const canceled=(await events()).slice(beforeCancel).filter(e=>e.type==='pointercancel');
      console.log('CDP cancel',JSON.stringify(canceled));
      assert.equal(canceled.length,2);
      await idle('cancel');
      // Explicit capture loss, distinct from a browser/OS cancellation.
      const lost=await stick();
      const id=await game.evaluate(()=>{
        const el=document.querySelector('#stick'),id=qa.filter(e=>e.type==='pointerdown').at(-1).id;
        if(!el.hasPointerCapture(id)) throw Error('no active capture');
        el.releasePointerCapture(id);
        return id;
      });
      await move({...lost,x:lost.x+8});
      assert((await events()).some(e=>e.id===id && e.type==='lostpointercapture' && e.trusted));
      await idle('capture released');await end();
      for(const [width,height] of [[844,390],[568,320],[390,844]]){
        await stick();
        await page.setViewportSize({width,height});await wait(500);
        await idle('resize held');
        await end();
        await checkLayout(width+'x'+height);
        await dual(width===568);
      }
      // Keep the left thumb down while the right thumb pauses. After
      // resuming, moving the old contact must not drive the next scene.
      const held=await stick();
      const pause={id:2,...await center('#play [data-code="Escape"]')};
      await start(held,pause);await end(pause);await mode('menu');
      await wait(320);
      const resume=menuPoint(await size(),330,3);
      await start(held,resume);await end(resume);await mode('playing');
      await move({...held,x:held.x+6});
      await idle('pause held through resume');await end();
    }
    const log=await events();
    const pointers=log.filter(e=>e.kind==='touch');
    assert(pointers.length>0 && pointers.every(e=>e.trusted));
    const virtual=log.filter(e=>e.code==='KeyW');
    console.log('trusted touch events',pointers.length,'virtual W',virtual.length);
    assert(virtual.length>0 && virtual.every((e,i)=>e.type===(i%2?'keyup':'keydown')) && virtual.length%2===0);
    assert.deepEqual(errors,[]);
    console.log('PASS',host?'window blur':'touch, multitouch, cancellation, rotation, pause');
  } catch(e){
    await shot(host?'host-error':'error');throw e;
  } finally {await ctx.close();}
}
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin='http://127.0.0.1:'+server.address().port;
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try {await run(browser,origin,false);await run(browser,origin,true);}
  finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
