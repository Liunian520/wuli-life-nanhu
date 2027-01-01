// Run against a built public bundle. All network responses are isolated fixtures.
const assert = require('node:assert/strict');
const {chromium} = require('playwright');
const path = require('node:path'), fs = require('node:fs');
const id = process.argv[2], out = process.argv[3];
assert.match(id, /^[a-f0-9]{16}$/);
const base = 'https://app.liunianai.cn/nanhu/' + id + '/';
const dir = path.resolve(__dirname,'../output/public-web',id);
const files = JSON.parse(fs.readFileSync(path.join(dir,'manifest.json')));
const news = [
  {title:'骑行与碰撞',body:'骑车',priority:2,action_url:'javascript:void(0)'},
  {title:'停用',enabled:false,priority:99},
  {title:'晴雨交替，时段轮换',body:'晴天和阴天各占三成。\n雨天占四成。',priority:4,action_url:'https://example.org/first'},
  {title:' ',body:' ',priority:9},
  {title:'逛南湖 · 从博学广场到梅岭',content:'<b>公告</b>\n'+'沿着步道去看花。\n'.repeat(45),priority:3,action_url:'https://example.org/second'},
  {title:'守馆榜与校园挑战',message:'守住图书馆',priority:2}
];
async function run(browser,width,height,touch) {
  const ctx=await browser.newContext({viewport:{width,height},isMobile:touch,hasTouch:touch,
    deviceScaleFactor:touch?2:1,serviceWorkers:'block'});
  let announcements=news;
  const errors=[];
  await ctx.route('**/*', r=>{
    const url=r.request().url();
    if(url.includes('/api/v1/app/bootstrap?'))return r.fulfill({json:{ok:true,data:{announcements}}});
    if(url.endsWith('/nanhu-session.php'))return r.fulfill({json:{ttl:120}});
    if(!url.startsWith(base)) return r.abort();
    const key=url.slice(base.length).split('?')[0]||'index.html';
    return Object.hasOwn(files,key)?r.fulfill({path:path.join(dir,'site',key)}):r.abort();
  });
  const p=await ctx.newPage(), cdp=await ctx.newCDPSession(p);
  p.on('pageerror',err=>errors.push(err.message));
  await p.addInitScript(()=>{window.opened=[];window.open=(...args)=>window.opened.push(args);});
  const panel=p.locator('#notices'), next=panel.getByRole('button',{name:'下一条公告'}),
    prev=panel.getByRole('button',{name:'上一条公告'}), article=panel.locator('article');
  const shot=async name=>{if(out)await p.screenshot({path:path.join(out,width+'-'+name+'.png'),scale:'css'});};
  const check=async (n,total=4)=>{
    await p.locator('#notices[data-page="'+n+'"]:visible').waitFor({timeout:10000});
    assert.equal(await panel.locator('header span').textContent(),n+' / '+total);
    if(total===4)assert.equal(await panel.locator('h2').textContent(),news[[2,4,0,5][n-1]].title);
  };
  const drag=async(dx,dy,cancel=false)=>{
    const b=await article.boundingBox(), rot=width<height;
    const start={x:b.x+b.width*.5,y:b.y+b.height*.5};
    const send=(type,t)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints:t==null?[]:[
      {x:start.x+(rot?-dy:dx)*t,y:start.y+(rot?dx:dy)*t,id:1}]});
    await send('touchStart',0);await send('touchMove',.55);await send('touchMove',1);
    await send(cancel?'touchCancel':'touchEnd');
  };
  try {
    await p.goto(base);
    await p.locator('canvas[data-menu-page="title"][data-mode="menu"]').waitFor({timeout:70000});
    if(touch)await p.locator('#open-notices').tap();
    else await p.keyboard.press('u');
    await check(1);
    await shot('first');
    if(touch){
      const dims=await next.boundingBox();
      assert(Math.min(dims.width,dims.height)>=43);
      assert(dims.x>=0&&dims.y>=0&&dims.x+dims.width<=width+1&&dims.y+dims.height<=height+1);
      await next.tap();await check(2);
      assert.equal(await article.locator('b').count(),0);
      await drag(0,-44);
      await p.waitForFunction(()=>document.querySelector('#notices article').scrollTop>0);
      await drag(-72,0,true);
      await p.waitForTimeout(300);await check(2);
      await drag(-72,0);await check(3);
      assert.equal(await article.evaluate(a=>a.scrollTop),0);
      await next.tap();await check(4);
      await drag(-72,0);await check(1);
      await drag(72,0);await check(4);
      await prev.tap();await check(3);
      await p.locator('#menu-tools [data-code="Escape"]').tap();
    } else {
      await p.keyboard.press('ArrowLeft');await check(4);
      await p.keyboard.press('d');await check(1);
      await p.keyboard.press('ArrowRight');await check(2);
      await p.keyboard.press('ArrowDown');
      await p.keyboard.press('Enter');
      await p.waitForFunction(()=>window.opened.length>0);
      assert.deepEqual(await p.evaluate(()=>window.opened),[['https://example.org/second','_blank','noopener,noreferrer']]);
      await next.click();await check(3);
      await prev.click();await check(2);
      await p.keyboard.press('Escape');
    }
    await panel.waitFor({state:'hidden'});
    await p.locator('canvas[data-menu-page="title"]').waitFor();
    if(!touch){
      await p.keyboard.press('u');await panel.waitFor();
      announcements=[{title:'仅一条',body:'测试'}];
      await p.keyboard.press('Enter');
      await check(1,1);
      assert(await next.isHidden());
      announcements=[];
      await p.keyboard.press('Enter');
      await panel.waitFor({state:'hidden'});
    }
    assert.deepEqual(errors,[]);
    console.log('PASS',width,height,touch?'touch':'desktop');
  } catch(e){await shot('error');console.log('errors',errors);throw e;}
  finally{await ctx.close();}
}
(async()=>{
  const b=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  try{
    for(const args of [[1280,720,false],[390,844,true],[844,390,true],[568,320,true]]){
      if(!process.env.NOTICE_WIDTH || +process.env.NOTICE_WIDTH===args[0])await run(b,...args);
    }
  } finally{await b.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
