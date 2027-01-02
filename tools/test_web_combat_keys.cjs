// Run against the local Standard build with a fresh context per fixture.
// Observe the HUD words emitted by the running game without changing inputs or saves.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path'),http=require('node:http');
const root=path.resolve(__dirname,'../web');
const mime={html:'text/html',js:'application/javascript',wasm:'application/wasm',css:'text/css'};
const server=http.createServer((req,res)=>{
  const name=new URL(req.url,'http://localhost').pathname.slice(1)||'index.html';
  const type=mime[path.extname(name).slice(1)];
  if(name.endsWith('.mp3')) return res.writeHead(204).end();
  if(!type || !/^[\w.-]+$/.test(name) || !fs.existsSync(path.join(root,name))) return res.writeHead(404).end();
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'});
  fs.createReadStream(path.join(root,name)).pipe(res);
});

async function exercise(browser, origin, scenario) {
  const mobile = scenario === 'touch';
  const guard = scenario === 'library';
  const ctx = await browser.newContext({
    viewport: mobile ? {width:844,height:390} : {width:1280,height:720},
    isMobile:mobile, hasTouch:mobile,
  });
  try {
    await ctx.route('**/*', r => new URL(r.request().url()).origin === origin ? r.continue() : r.abort());
    const page = await ctx.newPage(), errors = [];
    if (mobile) await page.addInitScript(() => {
      // Isolated inventory with a 50-round P90 in the SMG slot. Its capacity
      // differs from the default 40-round MP7 even though both use kind 2.
      const guns = Array(35).fill(0);
      guns[15] = guns[31] = 1;
      localStorage.setItem('nanhu.extraction.v3', 'NANHU3 ' +
        [0,7,0,15,31,1,1,120,20,2,240,40,4,0,0,...guns,0,0,1,1].join(' '));
    });
    page.on('pageerror', e => errors.push(e.message));
    await page.addInitScript(() => {
      const original = WebAssembly.instantiate;
      window.hud = {};
      WebAssembly.instantiate = function (mod, imports) {
        const touch = imports.env.nanhu_touch;
        imports.env.nanhu_touch = flags => {
          if (flags >= 0 && (flags & 64)) {
            window.hud = {
              kind: (flags >> 10) & 15, rounds: (flags >> 14) & 255,
              reserve: (flags >> 22) & 255, loading: !!(flags & 512),
              ads: !!(flags & 128), vehicle: flags & 15,
              intro: !!(flags & (1 << 30)), library: !!(flags & 32),
            };
          }
          return touch(flags);
        };
        return original.apply(this, arguments);
      };
    });
    const wait = ms => page.waitForTimeout(ms);
    const press = async k => {
      await page.keyboard.press(k, {delay:80});
      await wait(320);
    };
    const state = () => page.evaluate(() => window.hud);
    const weapon = kind => page.waitForFunction(k => hud.kind === k, kind, {timeout:4500});
    const confirm = mobile ? 'Enter' : 'NumpadEnter';
    await page.goto(origin);
    await page.waitForSelector('#glcanvas[data-mode="menu"]', {timeout:90000});
    await wait(650);
    await press(confirm);
    for (let i=0; i<(guard ? 3 : 2); i++) await press('ArrowDown');
    await press(confirm);
    if (!guard) await press(confirm);
    await press(confirm);
    await page.waitForSelector('#glcanvas[data-menu-page="fitting"]', {timeout:6000});
    await press(confirm);
    await page.waitForSelector('#glcanvas[data-mode="playing"]', {timeout:72000});
    if (guard) { await wait(900); await press('Space'); }
    await page.waitForFunction(() => hud.kind > 0 && !hud.intro);
    await wait(530);
    const start = await state();
    assert.equal(start.library, guard);
    assert.equal(start.kind, 2);
    if (mobile) {
      assert.equal(start.rounds, 50);
      await page.tap('#reload');
      await page.waitForFunction(() => document.querySelector('#toast').textContent === '弹匣已满');
      assert(!(await state()).loading);
      await page.tap('#fire');
      await page.waitForFunction(n => hud.rounds < n, start.rounds);
      const spent = await state();
      assert.equal(await page.locator('#toast').textContent(), '');
      await page.tap('#reload');
      await page.waitForFunction(() => hud.loading);
      assert.notEqual(await page.locator('#toast').textContent(), '弹匣已满');
      await page.waitForFunction(() => !hud.loading);
      const refill = await state();
      assert.equal(refill.rounds, start.rounds);
      assert.equal(refill.reserve, spent.reserve - start.rounds + spent.rounds);
      await page.tap('#skills');
      await page.tap('#spells button:not(.solo-only)[data-code="Digit3"]');
      await weapon(9);
      assert(await page.locator('#scope').isHidden(), 'ordinary dagger uses a left-button combo');
      await page.tap('#swap');
      await weapon(2);
      // Hold through automatic reloads. The last round must leave the
      // untouched sniper in the pack and the knife sheathed.
      const cdp = await ctx.newCDPSession(page);
      const fire = await page.locator('#fire').boundingBox();
      await cdp.send('Input.dispatchTouchEvent', {type:'touchStart',
        touchPoints:[{id:1, x:fire.x+fire.width/2, y:fire.y+fire.height/2}]});
      await page.waitForFunction(() => hud.kind !== 2, null, {timeout:45000});
      await wait(420);
      assert.equal((await state()).kind, 0);
      assert.equal(await page.locator('#weapon strong').textContent(), '专业普攻');
      assert.equal(await page.locator('#weapon span').textContent(), '无限');
      assert(await page.locator('#reload').isDisabled());
      await cdp.send('Input.dispatchTouchEvent', {type:'touchEnd',touchPoints:[]});
      await page.tap('#skills');
      await page.tap('#spells button:not(.solo-only)[data-code="Digit3"]');
      await weapon(9);
      await page.tap('#swap');
      await weapon(0);
      await page.tap('#swap');
      await weapon(4);
      const sniper = await state();
      assert.equal(sniper.rounds + sniper.reserve, 20);
    } else {
      if (guard) {
        await page.keyboard.down('c');
        await page.keyboard.down('w');
        await wait(540);
        await page.keyboard.up('w');
        await page.keyboard.up('c');
        assert.equal((await state()).vehicle, 0);
      }
      await press('2');
      await weapon(4);
      if (!guard) {
        await page.mouse.click(500,330,{button:'right'});
        await page.waitForFunction(() => hud.ads);
      }
      await press('Numpad3');
      await weapon(9);
      assert(!(await state()).ads);
      await press(guard ? 'f' : 'i');
      assert.equal((await state()).vehicle, 0);
      await page.mouse.click(450,330);
      await wait(420);
      await press('Numpad1');
      await weapon(2);
      await page.mouse.down();
      await wait(530);
      await page.mouse.up();
      await wait(215);
      const fired = await state();
      assert(fired.rounds < start.rounds);
      await press('r');
      assert((await state()).loading);
      await page.waitForFunction(() => !hud.loading);
      const loaded = await state();
      assert.equal(loaded.rounds, start.rounds);
      assert.equal(loaded.reserve, fired.reserve - start.rounds + fired.rounds);
      await press('Tab');
      await weapon(4);
      await page.mouse.wheel(0,110);
      await weapon(9);
      await press('1');
      await weapon(2);
      if (!guard) {
        for (const k of ['4','5','6','Numpad7','8','9','q','e']) {
          await press(k);
          assert.equal((await state()).kind, 2, k);
        }
      }
      await press('Escape');
      await page.waitForSelector('#glcanvas[data-mode="menu"]');
      await press('Enter');
      await press('3');
      await weapon(9);
    }
    assert.deepEqual(errors, []);
    console.log('PASS', scenario);
  } finally {
    await ctx.close();
  }
}

(async () => {
  await new Promise(resolve => server.listen(0,'127.0.0.1',resolve));
  const origin = 'http://127.0.0.1:' + server.address().port;
  let browser;
  try {
    browser = await chromium.launch({channel:process.env.CHANNEL || 'msedge', args:['--mute-audio']});
    for (const mode of ['invasion','library','touch']) await exercise(browser,origin,mode);
  } finally {
    await browser?.close();
    server.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
