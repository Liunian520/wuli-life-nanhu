// Run with Node, Playwright and a public package from build_public_web.py.
// No live requests. Fake only the seat service and serve local immutable files.
const assert = require('node:assert/strict');
const path = require('node:path');
const fs = require('node:fs');
const { chromium } = require('playwright');

async function test() {
  const id = process.argv[2];
  assert.match(id, /^[0-9a-f]{16}$/);
  const root = path.resolve(__dirname, '../output/public-web', id);
  const files = JSON.parse(fs.readFileSync(path.join(root, 'manifest.json')));
  // Test current loader changes without packaging or modifying the saved fixture.
  let loader;
  if (process.argv.includes('--source')) {
    const bundle = fs.readFileSync(path.join(root,'site','delivery.js'),'utf8');
    const assets = JSON.parse(bundle.match(/const files = (\{.*\});/)[1]);
    loader = fs.readFileSync(path.join(__dirname,'../web/delivery.js'),'utf8')
      .replace('/*PUBLIC_ASSETS*/null',JSON.stringify(assets));
  }
  const site = 'https://app.liunianai.cn';
  const base = site + '/nanhu/' + id + '/';
  const browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL || 'msedge', headless:true});
  try {
    const ctx = await browser.newContext({viewport:{width:844,height:390},isMobile:true,hasTouch:true});
    const downloads = [], seats = [], errors = [];
    let busy = true, truncate = false, disconnected = false, badField = false;
    await ctx.route('**/*', r => {
      const url = r.request().url();
      if (url === site + '/nanhu-session.php') {
        const {op,build} = JSON.parse(r.request().postData());
        if (build === 'aaaaaaaaaaaaaaaa') return r.fulfill({json:{current:id}});
        if (!seats.length) assert.equal(build,id);
        seats.push(op);
        if (disconnected) return r.abort('internetdisconnected');
        return r.fulfill(busy ? {status:429,json:{full:false,retry:3}} : {json:{ttl:120}});
      }
      if (url === site+'/nanhu/aaaaaaaaaaaaaaaa/') return r.fulfill({path:path.join(root,'site','index.html')});
      if (url.startsWith(site+'/nanhu/aaaaaaaaaaaaaaaa/')) {
        const key = new URL(url).pathname.split('/').pop();
        assert(!/\.(bin|wasm)$/.test(key));
        if (loader && key==='delivery.js') return r.fulfill({body:loader,contentType:'application/javascript'});
        return Object.hasOwn(files,key) ? r.fulfill({path:path.join(root,'site',key)}) : r.abort();
      }
      if (!url.startsWith(base)) return r.abort();
      const file = url.slice(base.length).split('?')[0] || 'index.html';
      if (!Object.hasOwn(files, file)) return r.abort();
      if (loader && file==='delivery.js') return r.fulfill({body:loader,contentType:'application/javascript'});
      if (/\.(bin|wasm)$/.test(file)) downloads.push(file);
      if (badField && (file === 'field.bin' || file.startsWith('field-0-'))) {
        return r.fulfill({body:'damaged library pack'});
      }
      if (truncate && file.startsWith('raid-0-')) return r.fulfill({body:'truncated'});
      return r.fulfill({path:path.join(root,'site',file)});
    });
    const page = await ctx.newPage();
    page.on('pageerror', e => errors.push(e.message));
    await page.addInitScript(() => {
      window.bootSteps = [];
      new MutationObserver(() => {
        const step = document.getElementById('step');
        if (!step) return;
        const value = +document.getElementById('rail').getAttribute('aria-valuenow');
        const row = [step.textContent, value];
        const prev = bootSteps.at(-1);
        if (!prev || prev[0] !== row[0] || prev[1] !== value) bootSteps.push(row);
      }).observe(document, {subtree:true,childList:true});
    });
    const menu = () => page.waitForFunction(() => document.querySelector('canvas').dataset.mode === 'menu');
    const cached = async () => {
      for (let attempt = 0; attempt < 120; ++attempt) {
        if (await page.evaluate(async () => {
          const keys = await (await caches.open('nanhu-assets-v1')).keys();
          return ['raid.bin/', 'nanhu.wasm/'].every(name => keys.some(r => r.url.includes(name)));
        })) return;
        await page.waitForTimeout(100);
      }
      assert.fail('menu did not cache both assets');
    };
    await page.goto(site+'/nanhu/aaaaaaaaaaaaaaaa/');
    await page.waitForURL(base);
    await page.waitForFunction(() => document.getElementById('access').textContent.includes('稍后'));
    assert.equal(downloads.length,0);
    busy = false;
    await menu();
    await cached();
    const steps = await page.evaluate(()=>bootSteps);
    assert.equal(steps.at(-1)[1],100);
    assert(steps.every((row,i)=>!i || steps[i-1][1]<=row[1]));
    for (let i=1; i<=8; i++) assert(steps.some(([text])=>text.endsWith(i+' / 8')));
    assert(!await page.locator('#message').isVisible());
    await page.locator('#fps').waitFor({state:'visible'});
    assert.match(await page.locator('#fps b').innerText(),/^[1-9]\d*$/);
    assert.equal(await page.locator('#fps').evaluate(el=>getComputedStyle(el).pointerEvents),'none');
    console.log('PASS all scene steps, completed progress, menu handoff and FPS meter');
    assert.equal(downloads.filter(f=>f.startsWith('nanhu-')).length,3);
    assert.equal(downloads.filter(f=>f.startsWith('raid-')).length,3);
    assert.equal(downloads.length,6);
    await page.evaluate(() => window.dispatchEvent(new Event('pagehide')));
    assert.equal(await page.evaluate(() => window.nanhuDelivery.allowed()), false);
    await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent('pageshow',{persisted:true})));
    await page.waitForFunction(() => window.nanhuDelivery.allowed());
    assert(seats.includes('leave'));
    downloads.length = 0;
    await page.reload();
    await menu();
    await page.waitForTimeout(800);
    await page.evaluate(() => window.nanhuDelivery.get('raid.bin').then(() => true));
    assert.deepEqual(downloads,[]);
    // A normal title visit must never download library equipment. Enter
    // through the actual menus and corrupt both a chunk and its fallback.
    const at = name => page.waitForSelector('#glcanvas[data-menu-page="'+name+'"]');
    const tap = async (x, y, depot=false) => {
      const scale = 390 / (depot ? 686 : 720);
      const left = depot ? (844 - 1058 * scale) / 2 : 844 * .076;
      await page.touchscreen.tap(left + x * scale,195 + (y - (depot ? 328 : 360)) * scale);
      await page.waitForTimeout(330);
    };
    const openArmory = async () => {
      await at('title');
      await tap(116,307);
      await at('panel');
      assert(!downloads.some(f=>f.startsWith('field')));
      await tap(138,435);
      await at('library');
      await tap(244,575);
    };
    // The first tab now previews equipped guns and awaits the pack before
    // drawing the depot. A corrupt download must be retried before this step.
    const selectGuns = async () => {
      await at('depot');
      await page.locator('#raid-load').waitFor({state:'hidden'});
      // Both tabs report "depot". Verify a real purchase before switching.
      assert.equal(await page.locator('#pad').getAttribute('data-mode'), '5');
      const bank = () => page.evaluate(() => localStorage.getItem('nanhu.extraction.v3'));
      const before = await bank();
      await tap(939,256,true);
      const balance = before ? Number(before.split(' ')[1]) : 3000;
      await page.waitForFunction(expected => {
        const saved = localStorage.getItem('nanhu.extraction.v3');
        return saved && Number(saved.split(' ')[1]) === expected;
      }, balance - 120, {timeout:5000});
      await tap(390,106,true);
      await at('depot');
    };
    badField = true;
    await openArmory();
    const retry = page.locator('#raid-load button');
    await retry.waitFor({state:'visible'});
    assert(downloads.some(f=>f.startsWith('field-0-')) && downloads.includes('field.bin'));
    badField = false;
    await retry.tap();
    await page.locator('#raid-load').waitFor({state:'hidden'});
    await page.waitForFunction(async () => (await (await caches.open('nanhu-assets-v1')).keys())
      .some(k=>k.url.includes('/field.bin/')));
    await page.waitForFunction(()=>document.querySelector('canvas').dataset.menuPage==='depot');
    await selectGuns();
    await page.waitForTimeout(600);
    assert.deepEqual(errors,[]);
    downloads.length = 0;
    await page.reload();
    await menu();
    await page.waitForTimeout(800);
    await openArmory();
    await selectGuns();
    await page.locator('#raid-load').waitFor({state:'hidden'});
    await page.waitForTimeout(600);
    assert.deepEqual(downloads,[]);
    console.log('PASS lazy library pack, failed integrity check, manual retry and warm armory');
    // Damaged cache must never reach the renderer. Recover via the full file
    // when one of the edge chunks is also damaged.
    await page.evaluate(async () => {
      const cache = await caches.open('nanhu-assets-v1');
      const key = (await cache.keys()).find(r => r.url.includes('raid.bin/'));
      await cache.put(key, new Response('damaged'));
    });
    truncate = true;
    await page.reload();
    await menu();
    await page.waitForFunction(() => !document.getElementById('preload').hidden || performance.now()>3500);
    await page.evaluate(() => window.nanhuDelivery.get('raid.bin').then(() => true));
    assert(downloads.includes('raid.bin'));
    assert(!downloads.some(f=>f.startsWith('nanhu')));
    // Exercise throttled background tabs and renewal without wall-clock delays.
    await page.clock.install();
    const before = seats.length;
    const visibility = hidden => page.evaluate(value => {
      Object.defineProperty(document, 'hidden', {configurable:true, value});
      document.dispatchEvent(new Event('visibilitychange'));
    }, hidden);
    await visibility(true);
    assert(!await page.locator('#fps').isVisible());
    assert.equal(await page.evaluate(() => window.nanhuFrameDue(performance.now())), false);
    const leave = page.waitForResponse('**/nanhu-session.php', {timeout:5000});
    await page.clock.fastForward(20500);
    await leave;
    assert.deepEqual(seats.slice(before), ['leave']);
    await visibility(false);
    await page.waitForFunction(() => window.nanhuDelivery.allowed());
    assert.equal(seats.at(-1), 'join');
    const beat = page.waitForResponse(r => r.url().endsWith('/nanhu-session.php') &&
      JSON.parse(r.request().postData()).op === 'beat', {timeout:5000});
    await page.clock.fastForward(44000);
    await beat;
    assert.equal(await page.evaluate(() => window.nanhuDelivery.allowed()), true);
    if (loader) {
      // Expire the lease while offline. Reconnect without reloading the page
      // or downloading another copy of the cached assets.
      const count = downloads.length;
      const saved = () => page.evaluate(() => ['nanhu.settings.v1','nanhu.records.v1'].map(k=>localStorage.getItem(k)));
      await page.evaluate(() => {
        localStorage.setItem('nanhu.settings.v1','65864');
        localStorage.setItem('nanhu.records.v1','[11,5900,8800]');
      });
      for (let cycle = 0; cycle < 3; cycle++) {
        disconnected = true;
        await ctx.setOffline(true);
        await page.waitForFunction(()=>!navigator.onLine,null,{polling:100,timeout:5000});
        const failed = page.waitForEvent('requestfailed',{predicate:r=>r.url().endsWith('/nanhu-session.php'),timeout:5000});
        await page.clock.fastForward(125000);
        await failed;
        await page.locator('#access').getByText(/网络中断/).waitFor({timeout:5000});
        assert.equal(await page.evaluate(()=>window.nanhuDelivery.allowed()),false);
        disconnected = false;
        const joined = page.waitForResponse(r=>r.url().endsWith('/nanhu-session.php') &&
          JSON.parse(r.request().postData()).op==='join',{timeout:5000});
        await ctx.setOffline(false);
        await joined;
        await page.waitForFunction(()=>window.nanhuDelivery.allowed(),null,{polling:100,timeout:5000});
        assert.equal(downloads.length,count);
        assert.deepEqual(await saved(), ['65864','[11,5900,8800]']);
      }
      console.log('PASS source loader, three offline lease expiries and rejoins, unchanged saves and no downloads');
    }
    assert.deepEqual(errors,[]);
    console.log('PASS admission/retry, release, hidden pause, heartbeat, preload, zero warm downloads, corrupt cache and CDN fallback');
  } finally { await browser.close(); }
}
test().catch(e => {console.error(e);process.exitCode=1;});
