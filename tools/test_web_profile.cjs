// node tools/test_web_profile.cjs <public package id>. All requests intercepted.
const { chromium } = require('playwright');
const fs = require('node:fs'), path = require('node:path'), assert = require('node:assert/strict');
(async () => {
  const id = process.argv[2];
  assert.match(id, /^[a-f0-9]{16}$/);
  const dir = path.resolve(__dirname, '../output/public-web', id);
  const files = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json')));
  const base = 'https://app.liunianai.cn/nanhu/' + id + '/';
  const browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL || 'msedge'});
  try {
    for (const touch of [true,false]) {
      const viewport = touch ? {width:390,height:844} : {width:1280,height:720};
      const ctx = await browser.newContext({viewport,isMobile:touch,hasTouch:touch,deviceScaleFactor:touch?3:1});
      const page = await ctx.newPage();
      const errors = [], saves = [], reads = [];
      page.on('pageerror', e=>errors.push(e.message));
      let name='南湖学子';
      await ctx.route('**/*',r=>{
        const u=new URL(r.request().url());
        let data={};
        if (u.href.startsWith(base)) {
          const f=u.pathname.split('/').pop()||'index.html';
          return Object.hasOwn(files,f)?r.fulfill({path:path.join(dir,'site',f)}):r.abort();
        }
        if(u.pathname==='/nanhu-session.php')return r.fulfill({json:{ttl:120}});
        if(u.pathname.endsWith('device-session')) data={guest_token:'lngt1.mock.session',expires_in:3600};
        if(u.pathname.endsWith('/me')) { reads.push(name);data={display_name:name,total:0}; }
        if(u.pathname.endsWith('/profile')) {
          const req=r.request();
          saves.push([req.method(),req.headers()['x-lb-guest-token'],req.postDataJSON()]);
          name=req.postDataJSON().display_name;
          data={display_name:name};
        }
        return r.fulfill({json:{ok:true,data}});
      });
      const wait=ms=>page.waitForTimeout(ms);
      const tap = async (x,y)=>{
        if(touch) await page.touchscreen.tap(390-y*390/720,844*.076+x*390/720);
        else await page.mouse.click(1280*.076+x,y);
        await wait(320);
      };
      await page.goto(base);
      await page.waitForFunction(()=>document.querySelector('canvas').dataset.mode==='menu');
      await wait(350);
      await tap(95,412);
      await tap(98,600);
      const field=page.locator('#nickname');
      await field.waitFor({timeout:4500});
      assert.equal(await field.inputValue(),name);
      await field.fill('测!');
      await page.click('#name-form [type=submit]');
      assert(await field.isVisible());
      await page.click('#name-cancel');
      await wait(250);
      assert.equal(saves.length,0);
      await tap(98,600);
      await field.waitFor({timeout:4000});
      await field.fill('admin');
      await page.click('#name-form [type=submit]');
      await wait(300);
      assert.equal(saves.length,0);
      await tap(98,600);
      await field.waitFor({timeout:4000});
      await field.fill('');
      const cdp=await ctx.newCDPSession(page);
      await cdp.send('Input.imeSetComposition',{text:'南湖',selectionStart:2,selectionEnd:2});
      await page.evaluate(()=>document.getElementById('name-form').requestSubmit());
      assert(await field.isVisible());
      await cdp.send('Input.insertText',{text:'南湖小桨7'});
      assert.equal(await field.inputValue(),'南湖小桨7');
      if(touch) await page.tap('#name-form [type=submit]');
      else await field.press('Enter');
      await wait(650);
      assert.deepEqual(saves,[['POST','lngt1.mock.session',{display_name:'南湖小桨7'}]]);
      assert.equal(reads.at(-1),'南湖小桨7');
      await tap(98,600);
      assert.equal(await field.inputValue(),'南湖小桨7');
      await page.click('#name-cancel');
      await wait(180);
      if(touch) {
        await page.tap('#menu-tools [data-code=Escape]');
        await wait(300);
        await tap(96,309);await tap(96,245);await tap(96,601);
        await page.waitForSelector('canvas[data-menu-page="fitting"]');
        const dress=async(x,y)=>{
          await page.touchscreen.tap(390-y*390/720,422+(x-560)*390/720);
          await wait(320);
        };
        await dress(995,72);await field.waitFor({timeout:4000});
        assert.equal(await field.inputValue(),'南湖小桨7');
        await page.tap('#name-cancel');await wait(300);
        assert.equal(saves.length,1);
        await dress(955,634);
        await page.waitForFunction(()=>document.querySelector('canvas').dataset.mode==='playing',null,{timeout:6500});
        for(const scale of [5,1]){
          await cdp.send('Emulation.setPageScaleFactor',{pageScaleFactor:scale});
          await wait(450);
          const sizes=await page.evaluate(()=>{
            const rect=id=>document.getElementById(id).getBoundingClientRect();
            const v=visualViewport;
            return [v.scale,rect('stage').width/v.width,rect('glcanvas').height/v.height,rect('stick').width/v.width];
          });
          assert(Math.abs(sizes[0]-scale)<.01 && Math.abs(sizes[1]-1)<.01 && Math.abs(sizes[2]-1)<.01 && sizes[3]<.36,JSON.stringify(sizes));
          console.log('viewport, canvas, stick',sizes);
        }
      }
      assert.deepEqual(errors,[]);
      console.log('PASS',touch?'touch':'desktop','IME, cancel, confirm, one authenticated save, profile readback');
      await ctx.close();
    }
  } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
