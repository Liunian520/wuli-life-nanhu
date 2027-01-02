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

async function testRace(browser,origin,width,height,touch) {
  const ctx = await browser.newContext({viewport:{width,height},isMobile:touch,hasTouch:touch});
  await ctx.route('**/*',r => new URL(r.request().url()).origin===origin?r.continue():r.abort());
  const boards = ['race_central','race_outer','race_academy','race_south','race_double','race_switchback'];
  const viewed=[];
  // Serve isolated standings, without creating real runs or sending player data.
  await ctx.route('**/api/v1/app/leaderboards/**', async route=>{
    const u=new URL(route.request().url());
    const board=u.pathname.split('/').pop();
    if (!boards.includes(board)) return route.abort();
    if (route.request().method()==='OPTIONS') return route.fulfill({status:204,
      headers:{'access-control-allow-origin':origin,'access-control-allow-methods':'GET',
        'access-control-allow-headers':'*'}});
    viewed.push(board);
    return route.fulfill({status:200,headers:{'access-control-allow-origin':origin},
      json:{ok:true,data:{total:1,entries:[{rank:1,display_name:'赛道测试',score_value:153120,
        metadata:{lap1_ms:53000,lap2_ms:50120,lap3_ms:50000}}]}}});
  });
  const page = await ctx.newPage(), errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  const wait = t=>page.waitForTimeout(t);
  const key = async k=>{await page.keyboard.press(k,{delay:95});await wait(395)};
  const mode = s=>page.waitForSelector('#glcanvas[data-mode="'+s+'"]',{timeout:65000});
  const phase = s=>page.waitForSelector('#pad[data-race="'+s+'"]',{state:'attached',timeout:12500});
  const shot=async label=>{if(process.argv[2])await page.screenshot({path:path.join(process.argv[2],width+'-'+label+'.png')})};
  const menuClick=async (x,y,span=600)=>{
    const w=Math.max(width,height),h=Math.min(width,height);
    const k=Math.min(w/(span+80),h/720),a=Math.min(.076*w,128*k)+x*k,b=h/2+(y-360)*k;
    await page.touchscreen.tap(...(width<height?[width-b,a]:[a,b]));
    await wait(410);
  };
  try{
    await page.goto(origin);
    await mode('menu');await wait(550);
    if(touch){
      await menuClick(110,307,480);
      await menuClick(180,499);
      await shot('picker');
      const i=width===844?1:width===390?2:0;
      await menuClick(267,239+98*i);
      await shot('rank');
      assert.deepEqual(viewed,[boards[i]]);
      await menuClick(525,598,660);
      await menuClick(572,239+98*i);
      await shot('long-rank');
      assert.deepEqual(viewed,[boards[i],boards[i+3]]);
      await menuClick(525,598,660);
      // Preview the matching endurance layout, then cancel the fitting
      // screen and confirm the original ranked course is still selectable.
      await menuClick(360,239+98*i);
      await page.waitForSelector('#glcanvas[data-menu-page=fitting]',{timeout:5000});
      await shot('long-fitting');
      await key('Escape');
      await menuClick(230,239+98*i);
    }else{
      await key('Enter');await shot('modes');
      for(let i=0;i<4;i++)await key('ArrowDown');
      await key('Enter');await shot('picker');
      await key('b'); await shot('rank');
      assert.deepEqual(viewed,[boards[0]]);
      await key('Escape');await key('Escape');await key('Enter');
      await key('6');
      await page.waitForSelector('#glcanvas[data-menu-page=fitting]',{timeout:5000});
      await key('Escape');await key('1');
    }
    await page.waitForSelector('#glcanvas[data-menu-page=fitting]',{timeout:5000});
    await key('Enter');await mode('playing');await phase('grid');await shot('grid');
    if(touch){
      const button=code=>page.locator('#race-pad [data-code="'+code+'"]');
      const centre=async(code,id)=>{
        const rect=await button(code).boundingBox();assert(rect,code);
        assert(rect.x>=0&&rect.y>=0&&rect.x+rect.width<=width+1&&rect.y+rect.height<=height+1,code);
        return {x:rect.x+rect.width/2,y:rect.y+rect.height/2,id};
      };
      const cdp=await ctx.newCDPSession(page);
      const dispatch=(type,...touchPoints)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints});
      const knob=page.locator('#race-stick');
      const rect=await knob.boundingBox();
      assert(rect && rect.width >= 98 && Math.abs(rect.width-rect.height)<2);
      const turn=(x,y=0)=>({id:2,x:rect.x+rect.width*(.5+(width<height?-y:x)),
        y:rect.y+rect.height*(.5+(width<height?x:y))});
      const axis=()=>page.evaluate(()=>window.nanhuTouch.state(-26));
      const w=await centre('KeyW',1);
      await dispatch('touchStart',w);await dispatch('touchStart',w,turn(0));
      await phase('run');
      for(const c of ['Escape','KeyF','KeyR','Backspace','KeyS','Space','KeyW','ShiftLeft'])await centre(c,1);
      assert.equal(await page.locator('#race-pad .active').count(),2);
      await dispatch('touchMove',w,turn(-.32));await wait(100);
      assert.equal(await axis(),-1000);
      await dispatch('touchMove',w,turn(0));await wait(90);
      assert.equal(await axis(),0);
      await dispatch('touchMove',w,turn(.15));await wait(100);
      const partial=await axis();
      assert(partial>0 && partial<550);
      // Keep holding the throttle, even when one thumb strays well outside
      // the disc. Screen X/Y swap on portrait devices.
      await dispatch('touchMove',w,turn(.86,-.34));await wait(200);
      assert.equal(await axis(),1000);
      assert.equal(await page.locator('#race-pad .active').count(),2);
      await shot('drive');
      await dispatch('touchEnd');await wait(170);
      assert.equal(await axis(),0);
      assert.equal(await page.locator('#race-pad .active').count(),0);
      await dispatch('touchStart',turn(-.32));await wait(75);
      await dispatch('touchCancel');await wait(100);
      assert.equal(await axis(),0);
      await dispatch('touchStart',turn(.34));await wait(75);
      await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
      assert.equal(await axis(),0);
      await dispatch('touchEnd');
      // Losing focus pauses a live race. Resume before testing reset.
      await mode('menu');
      await page.evaluate(()=>window.dispatchEvent(new Event('focus')));
      await key('Enter');await mode('playing');await phase('run');
      assert.equal(await axis(),0);
      await dispatch('touchStart',turn(-.32));await wait(100);
      assert.equal(await axis(),-1000);
      await dispatch('touchEnd');await wait(100);
      assert.equal(await axis(),0);
      await button('KeyF').tap();await wait(450);await shot('recovered');
      await button('KeyR').tap();await phase('grid');
      if (width===568) {
        // On the central straight, deliberately miss the first right-angle
        // bend at full boost. No save edits or artificial game state.
        await dispatch('touchStart',w);await phase('run');await wait(1850);
        const nitro=await centre('ShiftLeft',2);
        await dispatch('touchStart',w,nitro);
        await phase('crash');await wait(200);
        assert.equal(await page.locator('#race-pad .active').count(),0);
        assert(await knob.isHidden() && await button('KeyF').isHidden());
        await dispatch('touchEnd');
        await shot('crash');
        await button('KeyR').tap();await phase('grid');await shot('new-life');
      }
      await button('KeyT').tap();await wait(280);await shot('next-grid');
      await button('Backspace').tap();
    }else{
      await key('Numpad3');await phase('run');
      await page.keyboard.down('w');await wait(1560);await key('Shift');await shot('drive');await page.keyboard.up('w');
      await key('f');await shot('recovered');await key('Escape');await mode('menu');
      await key('Enter');await mode('playing');await key('r');await phase('grid');
      await key('1');await phase('run');
      await page.keyboard.down('w');await wait(5400);await page.keyboard.up('w');
      await phase('run');await shot('injury');
      await key('f');await shot('injury-recovered');
      // A hidden dashboard must not hide the fatal result. Recovery cannot
      // turn a failed attempt back into a live one.
      await key('r');await phase('grid');await key('h');await phase('run');
      await page.keyboard.down('w');await wait(1850);await key('Shift');
      await phase('crash');await page.keyboard.up('w');await key('f');
      await phase('crash');await shot('crash');
      await key('Backspace');
    }
    await page.waitForFunction(()=>!document.querySelector('#pad').dataset.race,null,{timeout:5200});
    await mode('playing');
    if (touch) {
      // Leaving the cockpit returns to Daily. Start and reset a commute
      // through the actual palette, without carrying the challenge bike out.
      await page.tap('#more');
      await page.tap('#extras button:not(.raid-only)[data-code="F3"]');
      await page.waitForFunction(()=>document.querySelector('#ride').textContent==='下车');
      await page.tap('#more');
      await page.tap('#extras [data-code="KeyR"]');
      await page.waitForFunction(()=>document.querySelector('#ride').textContent==='骑车');
      await shot('daily-reset');
    }
    assert.deepEqual(errors,[]);
    console.log('PASS race',width,height,'selection, driving, recovery, restart, exit');
  } catch (e) {await shot('failed');throw e} finally {await ctx.close()}
}
(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const browser=await chromium.launch({channel:process.env.CHANNEL||'msedge',args:['--mute-audio']});
  try {
    for(const v of [[1280,720,false],[844,390,true],[390,844,true],[568,320,true]])
      await testRace(browser,'http://127.0.0.1:'+server.address().port,...v);
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>server.close());
