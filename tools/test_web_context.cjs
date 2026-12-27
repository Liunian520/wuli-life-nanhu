// Local Standard build. The badge is earned through gameplay in a fresh context.
// No storage writes by the harness, no synthetic context events or restoration.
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
  const type = mime[path.extname(name).slice(1)];
  if (name.endsWith('.mp3')) return res.writeHead(204).end();
  if (!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name))) return res.writeHead(404).end();
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'});
  fs.createReadStream(path.join(root,name)).pipe(res);
});

async function scenario(browser,origin,loss) {
  const name = loss ? 'loss' : 'control';
  const ctx = await browser.newContext({viewport:{width:1280,height:720},serviceWorkers:'block'});
  const p = await ctx.newPage();
  const errors=[];
  p.on('console',m=>{if(m.type()==='error' && !m.location().url.startsWith('https://app.liunianai.cn')) errors.push(m.text().slice(0,180));});
  p.on('pageerror',e=>errors.push(e.message));
  await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
  await p.addInitScript(()=>{
    const reads=window.recordReads=[];
    const get=Storage.prototype.getItem;
    Storage.prototype.getItem=function(key) {
      const value=get.call(this,key);
      if(key==='nanhu.records.v1') reads.push(value);
      return value;
    };
  });
  const mode=v=>p.waitForFunction(m=>document.querySelector('#glcanvas').dataset.mode===m,v,{timeout:30000});
  const wait=t=>p.waitForTimeout(t);
  const key=async k=>{await p.keyboard.press(k,{delay:65});await wait(200);};
  const shot=async suffix=>{if(output){fs.mkdirSync(output,{recursive:true});await p.screenshot({path:path.join(output,name+'-'+suffix+'.png')});}};
  const enter=async()=>{for(let i=0;i<3;i++) await key('Enter');await mode('playing');};
  const badge=()=>p.evaluate(()=>localStorage['nanhu.records.v1']);
  try {
    await p.goto(origin+'/');
    await mode('menu');
    assert(!await badge());
    await enter();
    for(let i=0;i<3;i++){
      await key('k');await wait(1000);await key('g');
    }
    await wait(350);
    await shot('earned');
    const row=await badge();
    console.log(name,'earned',row);
    assert.equal(row,'[8,0,0]');
    await key('w');
    let state;
    if(loss) {
      const active=await p.evaluate(()=>document.pointerLockElement===document.querySelector('#glcanvas'));
      console.log('before loss locked',active);
      assert(active);
      await p.keyboard.down('w');
      await p.mouse.down();
      const supported=await p.evaluate(()=>{
        const canvas=document.getElementById('glcanvas');
        const gl=canvas.getContext('webgl')||canvas.getContext('webgl2');
        const ext=gl.getExtension('WEBGL_lose_context');
        if(!ext) return false;
        const data=window.lossQA={lost:0,keys:0,mouse:0,frames:0};
        canvas.addEventListener('webglcontextlost',e=>{
          data.lost++;data.trusted=e.isTrusted;data.prevented=e.defaultPrevented;
        });
        canvas.addEventListener('keydown',()=>data.keys++);
        canvas.addEventListener('mousedown',()=>data.mouse++);
        const due=window.nanhuFrameDue;
        window.nanhuFrameDue=now=>{const ok=due(now);if(ok&&data.lost)data.frames++;return ok;};
        ext.loseContext();
        return true;
      });
      if(!supported){console.log('SKIP WEBGL_lose_context unavailable');return;}
      await p.waitForFunction(()=>window.lossQA.lost===1);
      await wait(500);
      await p.evaluate(()=>{window.lossQA.lockedBeforeProbe=!!document.pointerLockElement;});
      await p.mouse.up();await p.keyboard.up('w');
      await p.keyboard.press('m');
      await p.mouse.click(40,40);
      await wait(400);
      state=await p.evaluate(()=>{
        const canvas=document.getElementById('glcanvas');
        return {...window.lossQA,contextLost:canvas.getContext('webgl').isContextLost(),
          locked:!!document.pointerLockElement,player:document.body.innerText.trim().slice(0,350)};
      });
      console.log('loss state',JSON.stringify(state),'errors',JSON.stringify(errors.slice(0,4)));
      await shot('interrupted');
    }
    const reload=p.getByRole('button',{name:'重新加载',exact:true});
    const hasButton=loss && await reload.isVisible();
    if(hasButton) {
      await Promise.all([p.waitForEvent('load'),reload.click()]);
    } else await p.reload();
    await mode('menu');
    assert.equal(new URL(p.url()).origin,origin);
    const reads=await p.evaluate(()=>window.recordReads);
    assert.deepEqual(reads.slice(0,3),[row,row,row]);
    assert.equal(await badge(),row);
    await enter(); await key('F2');await mode('journal');await wait(250);
    await shot('readback');
    const error=await p.evaluate(()=>document.querySelector('canvas').getContext('webgl').getError());
    console.log(name,'reload OK',reads,'journal GL error',error);
    assert.equal(error,0);
    if(loss) {
      assert(state.trusted && state.contextLost && state.lost===1);
      assert.match(state.player,/图形.*(重新加载|刷新)/s);
      assert(hasButton);
      assert.equal(state.lockedBeforeProbe,false);
      assert.equal(state.locked,false);
      assert.equal(state.frames+state.keys+state.mouse,0);
    }
    assert.deepEqual(errors,[]);
  } finally {await ctx.close();}
}

(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin='http://127.0.0.1:'+server.address().port;
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try {await scenario(browser,origin,false);await scenario(browser,origin,true);}
  finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
