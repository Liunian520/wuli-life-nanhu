// Real browser keyboard traversal and window blur via a same-origin host.
// No dispatchEvent, DOM focus changes, storage injection or synthetic lock grants.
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
    '<!doctype html><button id="before">Before</button><iframe id="game" style="display:block;border:none;width:1024px;height:576px" src="/"></iframe><button id="after">After</button>');
  if(name.endsWith('.mp3')) return res.writeHead(204).end();
  const type=mime[path.extname(name).slice(1)];
  if(!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name))) return res.writeHead(404).end();
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'});
  fs.createReadStream(path.join(root,name)).pipe(res);
});
async function run(browser,origin) {
  const ctx=await browser.newContext({viewport:{width:1040,height:650},serviceWorkers:'block'});
  await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
  const page=await ctx.newPage();
  const errors=[];
  page.on('pageerror',e=>{errors.push(e.message);console.log('error',e.stack);});
  page.on('console',m=>{if(/panicked|borrowed|unreachable/i.test(m.text())) console.log('console',m.text().slice(0,300));});
  await page.addInitScript(()=>{
    const events=window.eventsQA=[];
    for(const type of ['blur','focus','keydown','keyup','mousedown','pointerlockchange','pointerlockerror']){
      window.addEventListener(type,e=>{
        if(e.target!==window && (type==='blur'||type==='focus')) return;
        const row={type,target:e.target===window?'window':e.target.id,code:e.code,trusted:e.isTrusted};
        events.push(row);
        if(e.code==='Tab') setTimeout(()=>row.blocked=e.defaultPrevented,0);
      },true);
    }
    // Observe actual perspective matrices submitted to WebGL; no game state changes.
    const proto=WebGLRenderingContext.prototype;
    const original=proto.uniformMatrix4fv;
    proto.uniformMatrix4fv=function(loc,transpose,v){
      if(v[3] || v[7] || v[11]) window.viewQA=Array.from(v);
      return original.apply(this,arguments);
    };
  });
  try {
    await page.goto(origin+'/host');
    const game=page.frames().find(f=>f.parentFrame());
    const wait=ms=>page.waitForTimeout(ms);
    const key=async k=>{await page.keyboard.press(k,{delay:65});await wait(235);};
    const shot=async name=>{if(output){fs.mkdirSync(output,{recursive:true});await page.screenshot({path:path.join(output,name+'.png')});}};
    const state=async label=>{
      const value=await game.evaluate(()=>{
        const canvas=document.querySelector('canvas');
        return {mode:canvas.dataset.mode,outer:parent.document.activeElement.id,focus:document.hasFocus(),
          canvas:document.activeElement===canvas,lock:document.pointerLockElement===canvas,
          ring:canvas.matches(':focus-visible') && getComputedStyle(canvas).outlineStyle!=='none',
          tab:eventsQA.filter(e=>e.type==='keydown' && e.code==='Tab').at(-1)?.blocked};
      });
      console.log(label,JSON.stringify(value));
      return value;
    };
    const mode=m=>game.waitForFunction(m=>document.querySelector('canvas').dataset.mode===m,m,{timeout:20000});
    await mode('menu');
    const traverse=async label=>{
      await page.click('#before');await key('Tab');
      const entry=await state(label+' in');
      await shot(label);
      await key('Tab');const next=await state(label+' out');
      await page.click('#after');await key('Shift+Tab');const reverse=await state(label+' back');
      await key('Shift+Tab');const prev=await state(label+' prev');
      await page.click('#before');await key('Tab');
      return {entry,next,reverse,prev};
    };
    const title=await traverse('title');
    await key('c');
    assert.equal(await game.locator('canvas').getAttribute('data-menu-page'),'title');
    for(let i=0;i<3;i++) await key('Enter');
    await game.locator('canvas[data-menu-page=fitting]').waitFor();
    await key('Escape');await game.locator('canvas[data-menu-page=panel]').waitFor();
    await key('Enter');await game.locator('canvas[data-menu-page=fitting]').waitFor();
    await key('Enter');await mode('playing');
    const active=await state('start');
    await key('Tab');const playTab=await state('play Tab');
    await key('Shift+Tab');const playBack=await state('play reverse');
    await key('Escape');const esc=await state('esc');
    await mode('menu');
    const pause=await traverse('pause');
    await key('Enter');await mode('playing');
    const resumed=await state('resume');
    if(resumed.lock) await key('v');
    const drag=await state('drag');
    const view=()=>game.evaluate(()=>window.viewQA);
    const a=await view();
    await page.keyboard.down('w');await wait(500);
    const b=await view();
    await page.click('#after');await wait(380);
    const outside=await state('held outside');
    await page.keyboard.up('w');await wait(150);
    const released=await page.evaluate(()=>eventsQA.filter(e=>e.code==='KeyW'));
    console.log('external keyup',JSON.stringify(released));
    await page.click('#before');await key('Tab');
    const back=await state('back');
    await key('Enter');await mode('playing');
    await wait(700);const c=await view();
    await wait(800);const d=await view();
    await page.keyboard.down('w');await wait(460);await page.keyboard.up('w');
    await wait(500);const e=await view();
    const delta=(x,y)=>Math.max(...x.map((v,i)=>Math.abs(v-y[i])));
    console.log('view matrix max delta (walk, idle, walk)',delta(a,b),delta(c,d),delta(d,e));
    const final=await state('final');
    const events=await game.evaluate(()=>eventsQA);
    console.log('events',JSON.stringify(events.filter(e=>e.code==='KeyW'||e.target==='window').slice(-8)));
    assert.deepEqual(errors,[]);
    for(const {entry,next,reverse,prev} of [title,pause]){
      assert(entry.canvas && entry.ring && reverse.canvas && reverse.ring);
      assert.equal(next.outer,'after');assert.equal(prev.outer,'before');
      for(const out of [next,prev]) assert(!out.focus && !out.lock && out.tab===false);
    }
    for(const play of [active,playTab,playBack,resumed]) {
      assert(play.canvas && play.focus && play.lock && play.mode==='playing');
    }
    assert(playTab.tab && playBack.tab);
    assert(esc.canvas && esc.focus && !esc.lock && esc.mode==='menu');
    assert(drag.canvas && drag.focus && !drag.lock && drag.mode==='playing');
    assert(!outside.focus && !outside.lock && outside.outer==='after' && outside.mode==='menu');
    assert.equal(released.length,1);
    assert(released[0].trusted && released[0].type==='keyup' && released[0].target==='after');
    assert(back.canvas && back.focus && !back.lock && back.mode==='menu');
    assert(final.canvas && final.focus && final.mode==='playing');
    assert(events.filter(e=>e.code==='Tab'||e.code==='Escape'||e.code==='KeyW').every(e=>e.trusted));
    assert.deepEqual(events.filter(e=>e.code==='KeyW').map(e=>e.type),['keydown','keydown','keyup']);
    assert(delta(a,b)>0.1 && delta(c,d)<0.001 && delta(d,e)>0.1);
    console.log('PASS keyboard traversal, capture, pause, external release, idle and replay');

    // Repeat on the standalone entry. Headless browser chrome is not a
    // reliable focus destination, so report its actual traversal separately.
    await page.goto(origin+'/');
    const standalone=async label=>{
      await page.waitForSelector('#glcanvas[data-mode="menu"]');
      for(const k of ['Tab','Shift+Tab','Shift+Tab','Tab']){
        await key(k);
        const s=await page.evaluate(()=>({
          focus:document.hasFocus(),target:document.activeElement.tagName,
          locked:!!document.pointerLockElement,
          blocked:eventsQA.filter(e=>e.code==='Tab' && e.type==='keydown').at(-1)?.blocked
        }));
        console.log(label,k,JSON.stringify(s));
        assert(!s.locked && !s.blocked);
        assert.equal(s.target, s.focus ? 'CANVAS' : 'BODY');
      }
      // Canvas focus was restored via the browser's own traversal.
      assert(await page.evaluate(()=>document.activeElement.id==='glcanvas'));
    };
    await standalone('direct title');
    const checkInput=async label=>{
      await page.waitForSelector('#glcanvas[data-mode="playing"]');
      await wait(550);
      const status=()=>page.evaluate(()=>({
        locked:document.pointerLockElement===document.querySelector('canvas'),
        denied:eventsQA.filter(e=>e.type==='pointerlockerror' && e.trusted).length,
        hint:document.querySelector('#message').textContent,
        focused:document.hasFocus() && document.activeElement.id==='glcanvas'
      }));
      let input=await status();
      console.log(label,JSON.stringify(input));
      if(!input.locked) {
        assert(input.denied>0 && input.hint.includes('拖动'));
        await key('v');await wait(400);
        const retry=await status();
        console.log('retry V',JSON.stringify(retry));
        assert(retry.locked || (retry.denied>input.denied && retry.hint.includes('拖动')));
        input=retry;
      }
      assert(input.focused);
      await page.mouse.move(520,320);await wait(250);
      const initial=await page.evaluate(()=>window.viewQA);
      if(!input.locked) await page.mouse.down();
      await page.mouse.move(640,310,{steps:6});
      if(!input.locked) await page.mouse.up();
      await wait(400);
      const turned=await page.evaluate(()=>window.viewQA);
      console.log(label,'turn matrix delta',delta(initial,turned));
      assert(delta(initial,turned)>0.01);
    };
    for(let i=0;i<4;i++) await key('Enter');
    await checkInput('direct start');
    await key('Escape');
    await standalone('direct pause');
    await key('Enter');
    await checkInput('direct resume');
    assert.deepEqual(errors,[]);
    console.log('PASS direct title, Escape, resume and mouse turn');
  } finally {await ctx.close();}
}
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try {await run(browser,'http://127.0.0.1:'+server.address().port);}
  finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
