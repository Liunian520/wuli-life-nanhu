// Run against a standalone Standard WASM build using a disposable Edge profile.
// No external pages or player data are used. Optional argument: screenshot folder.
const assert = require('node:assert/strict');
const {chromium} = require('playwright');
const fs = require('node:fs'), http = require('node:http'), path = require('node:path');
const root = path.resolve(__dirname, '../web');
const out = process.argv[2];
const mime = {html:'text/html; charset=utf-8',js:'text/javascript',css:'text/css',wasm:'application/wasm'};
const server = http.createServer((req,res) => {
  const name = req.url.split('?')[0].slice(1) || 'index.html';
  const type = mime[path.extname(name).slice(1)];
  if(!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name))) return res.writeHead(404).end();
  res.writeHead(200, {'Content-Type':type});
  fs.createReadStream(path.join(root,name)).pipe(res);
});
const bank = 'nanhu.extraction.v3';
async function run(browser,origin,width,height) {
  const ctx = await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true,serviceWorkers:'block'});
  await ctx.route('**/*', r => new URL(r.request().url()).origin===origin ? r.continue() : r.abort());
  // Also cover browsers whose storage works but Web Locks are unavailable.
  if (height>width) await ctx.addInitScript(()=>Object.defineProperty(navigator,'locks',{value:undefined}));
  const page = await ctx.newPage(), errors = [];
  page.setDefaultTimeout(18000);
  page.on('pageerror',e=>{errors.push(e.message); console.error(e.message);});
  const wait = (ms=320) => page.waitForTimeout(ms);
  const menu = name => page.waitForSelector('#glcanvas[data-menu-page="'+name+'"][data-mode=menu]');
  const shot = async name => {
    if(out) await page.screenshot({path:path.join(out,width+'-'+name+'.png')});
  };
  const portrait=height>width,w=Math.max(width,height),h=Math.min(width,height);
  async function hit(x,y,span=480) {
    const depot=span===1058, fitting=span===1120;
    const scale=depot?Math.min(w/1096,h/686):Math.min(w/(fitting?1120:span+80),h/720);
    const a=(depot||fitting?(w-span*scale)/2:Math.min(.076*w,128*scale))+x*scale;
    const b=h/2+(y-(depot?328:360))*scale;
    await page.touchscreen.tap(...(portrait?[width-b,a]:[a,b]));
    await wait();
  }
  const load = async () => {await page.goto(origin);await menu('title');await wait();};
  const enter = async () => {
    await hit(116,307);await menu('panel');await shot('modes');
    await hit(138,493,600);await menu('library');await shot('library');
  };
  const depot = async () => {await hit(244,575,486);await menu('depot');await shot('depot');};
  const read = () => page.evaluate(key=>localStorage.getItem(key),bank);
  const tap = async selector => {await page.tap(selector);await wait();};
  const purchase = () => hit(566,369,1058);
  try {
    await load();await enter();await depot();
    assert.equal(await read(),null);
    await purchase();
    const one=await read();
    assert.match(one,/^NANHU3 2880 /);
    await page.reload();await menu('title');await wait();await enter();await depot();
    await purchase();
    assert.match(await read(),/^NANHU3 2760 /);
    console.log('PASS', width, 'warehouse purchase, reload, second purchase');
    if(!portrait){
      await page.evaluate(key=>{
        const write=Storage.prototype.setItem;
        window.restore=()=>{Storage.prototype.setItem=write;};
        Storage.prototype.setItem=function(k,v){
          if(k===key) throw new DOMException('test','QuotaExceededError');
          return write.call(this,k,v);
        };
      },bank);
      await purchase();
      await page.waitForSelector('#record-warning:not([hidden])');
      assert.match(await read(),/^NANHU3 2760 /);
      await page.evaluate(()=>window.restore());
      await page.waitForFunction(key=>localStorage.getItem(key).startsWith('NANHU3 2640 '),bank);
      assert(await page.locator('#record-warning').isHidden());
      console.log('PASS',width,'quota denial and retry');
    }
    const snapshot = await read();
    await hit(930,109,1058);await shot('fitting');
    await hit(267,182,1058);
    assert.equal(await read(),snapshot);
    await hit(942,45,1058);await menu('library');
    if(portrait) await hit(369,199,486);
    const beforeStart=await read();
    await hit(75,570,486);await menu('fitting');
    await page.keyboard.down('b');await wait();await menu('fitting');
    await page.keyboard.up('b');
    await hit(742,632,1120);await menu('library');
    assert.equal(await read(),beforeStart,'back must not issue equipment');
    await hit(75,570,486);await menu('fitting');await shot('character');
    await hit(978,632,1120);
    await page.waitForSelector('#pad.solo[data-mode="1"]');
    await wait(450);await tap('#jump');await wait(700);
    await shot('play');
    assert.equal(await page.locator('#weapon strong').textContent(),'MP7');
    assert.equal(await page.locator('#jump').textContent(),'跳跃');
    await tap('#more');
    assert.deepEqual(await page.locator('#extras button:visible').allTextContents(),['左探头','右探头','全屏','静音','视角','镭射']);
    await tap('#extras [data-code=Comma]');
    assert(await page.locator('#extras').isHidden(),'a retargeted click reopened the palette');
    assert.equal(await page.locator('#pad.defense').count(),portrait?0:1);
    const selectors=['#skills','#more','#fire','#scope','#jump','#crouch','#swap','#reload','#stick','#play .top [data-code=KeyH]','#play .top [data-code=KeyM]'];
    const rects=[];
    for(const sel of selectors){
      const rect=await page.locator(sel).boundingBox();
      assert(rect && rect.x>=0 && rect.y>=0 && rect.x+rect.width<=width+1 && rect.y+rect.height<=height+1,sel+JSON.stringify(rect));
      for(const [other,r] of rects){
        const dx=Math.min(rect.x+rect.width,r.x+r.width)-Math.max(rect.x,r.x);
        const dy=Math.min(rect.y+rect.height,r.y+r.height)-Math.max(rect.y,r.y);
        assert(dx<=1||dy<=1,sel+' overlaps '+other+' '+dx+' '+dy);
      }
      rects.push([sel,rect]);
    }
    await tap('#skills');await shot('equipment');
    const tools=await page.locator('#spells button:visible').allTextContents();
    assert.deepEqual(tools,portrait?['主武器','狙击','近战','检视']:['主武器','狙击','近战','检视','广播']);
    await tap('#spells .solo-only[data-code=Digit3]');
    await page.waitForFunction(()=>document.querySelector('#weapon span').textContent==='近战');
    // Releasing a hidden palette must not strand the inspection key.
    await tap('#skills');
    const cdp = await ctx.newCDPSession(page);
    const key = await page.locator('#spells .solo-only[data-code=KeyF]').boundingBox();
    await page.evaluate(()=>{
      window.heldEvents=[];
      for(const type of ['keydown','keyup']) window.addEventListener(type,e=>{
        if(e.code==='KeyF') window.heldEvents.push(type);
      },true);
    });
    await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:key.x+key.width/2,y:key.y+key.height/2,id:7}]});
    await wait(420);
    assert.deepEqual(await page.evaluate(()=>window.heldEvents),['keydown']);
    await cdp.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});
    await wait();
    assert.deepEqual(await page.evaluate(()=>window.heldEvents),['keydown','keyup']);
    await tap('#swap');
    await page.waitForFunction(()=>document.querySelector('#weapon strong').textContent==='MP7');
    await tap('#play .top [data-code=KeyH]');
    await tap('#play .top [data-code=KeyM]');await page.waitForSelector('#glcanvas[data-mode=map]');
    await tap('#panels [data-code=Escape]');await page.waitForSelector('#glcanvas[data-mode=playing]');
    await tap('#play .top [data-code=Escape]');await menu('panel');
    await hit(110,330);await page.waitForSelector('#glcanvas[data-mode=playing]');
    console.log('PASS',width,'touch layout, equipment, map and pause/resume');
    if(!portrait){
      await page.reload();await menu('title');await wait();await enter();await depot();
      const other=await ctx.newPage();
      await other.goto(origin);await other.waitForSelector('#glcanvas[data-menu-page=title]');
      await other.evaluate(key=>localStorage.setItem(key,localStorage.getItem(key).replace(/^NANHU3 [0-9]+ /,'NANHU3 7900 ')),bank);
      await other.close();await page.bringToFront();await wait();await purchase();
      assert.match(await read(),/^NANHU3 7900 /);
      assert.match(await page.locator('#record-warning').textContent(),/其他页面/);
      await page.evaluate(key=>localStorage.setItem(key,'NANHU3 17'),bank);
      await page.reload();await menu('title');await wait();await enter();await depot();await purchase();
      assert.equal(await read(),'NANHU3 17');
      assert.match(await page.locator('#record-warning').textContent(),/无法读取/);
      console.log('PASS',width,'stale tab and corrupt save protection');
    }
    assert.deepEqual(errors,[]);
  } catch(e){await shot('failed');throw e;} finally {await ctx.close();}
}
(async()=>{
  if(out) fs.mkdirSync(out,{recursive:true});
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const url='http://127.0.0.1:'+server.address().port;
  const browser=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try {for(const size of [[568,320],[390,844]]) await run(browser,url,...size);}
  finally {await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;}).finally(()=>server.close());
