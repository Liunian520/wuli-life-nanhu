// Run with Node and Playwright. Only the guide controls are mounted, without a game.
const fs = require('node:fs'), path = require('node:path'), assert = require('node:assert/strict');
const {chromium} = require('playwright');
const read = name => fs.readFileSync(path.join(__dirname,'../web',name),'utf8');
const html = read('index.html'), touch = read('touch.js');
const styles = html.match(/<style>([\s\S]*?)<\/style>/)[1] + read('touch.css');
const guide = html.match(/<section id="guide"[\s\S]*?<\/section>/)[0]
  .replace(/<p>[\s\S]*?<\/p>/g,'<p>选择一个示例并查看说明。确认标题和内容后返回，或继续阅读下一节。</p>');
const tools = html.match(/<div id="menu-tools"[\s\S]*?<\/div>/)[0].replace('id="tips" hidden','id="tips"');
const bind = touch.slice(touch.indexOf("  byId('tips').addEventListener"),touch.indexOf('  // Multiple pointers'));
assert(bind.includes('dismiss'));
const fixture = '<!doctype html><html lang="zh-CN"><meta charset="utf-8"><style>'+styles+'</style>'+
  '<main id="stage"><canvas tabindex="0" id="glcanvas"></canvas><div id="message">准备中</div>'+
  '<div id="pad" data-mode="5">'+tools+guide+'</div><div id="record-warning" role="status">设置尚未保存，正在自动重试。</div></main>';
async function check(browser,width,height,zoom){
  const context = await browser.newContext({viewport:{width,height},reducedMotion:'reduce',serviceWorkers:'block'});
  try {
    await context.route('**/*', r=>r.abort());
    const page = await context.newPage();page.setDefaultTimeout(3500);
    const errors=[];
    page.setDefaultTimeout(3500);
    page.on('pageerror',e=>errors.push(e.message));
    await page.setContent(fixture);
    await page.addScriptTag({content:'const byId=id=>document.getElementById(id), canvas=byId("glcanvas"), guide=byId("guide");\n'+bind});
    const key=k=>page.keyboard.press(k);
    const readFocus=()=>page.evaluate(()=>document.activeElement.id||document.activeElement.tagName);
    const motion=()=>page.evaluate(()=>getComputedStyle(document.querySelector('#message'),'::after').animationName);
    assert.equal(await motion(),'none');
    await page.emulateMedia({reducedMotion:'no-preference'});
    assert.equal(await motion(),'campus-load');
    await page.emulateMedia({reducedMotion:'reduce'});
    await page.evaluate(()=>{canvas.dataset.mode='menu';byId('message').textContent=''});
    if(zoom) await page.addStyleTag({content:'#guide>div,#guide button,#record-warning{font-size:28px!important}#guide-heading{font-size:36px!important}'});
    await key('Tab');assert.equal(await readFocus(),'glcanvas');
    assert.equal(await page.locator('#glcanvas').evaluate(e=>getComputedStyle(e).outlineWidth),'3px');
    await key('Tab');await key('Tab');assert.equal(await readFocus(),'tips');
    const trigger=page.getByRole('button',{name:'触控指南',exact:true});
    const dialog=page.getByRole('dialog',{name:'触控指南'});
    assert.equal(await dialog.count(),0);
    assert.equal(await trigger.getAttribute('aria-haspopup'),'dialog');
    await key('Enter');await dialog.waitFor({timeout:2500});
    // Role selectors may still match inert elements. Check the browser's exposed tree.
    const cdp=await context.newCDPSession(page);
    const {nodes}=await cdp.send('Accessibility.getFullAXTree');
    const buttons=nodes.filter(n=>!n.ignored&&n.role.value==='button');
    assert.deepEqual(buttons.map(n=>n.name.value),['知道了，关闭触控指南']);
    assert.equal(await dialog.getByRole('heading',{name:'触控指南',level:2}).count(),1);
    const body=dialog.getByRole('group',{name:'指南正文',exact:true});
    assert(await body.evaluate(e=>e===document.activeElement));
    assert.equal(await body.getByRole('button',{name:/关闭触控指南/}).count(),1);
    assert(await page.locator('#glcanvas').evaluate(e=>e.inert));
    const metrics=await page.evaluate(()=>{
      const s=guide.firstElementChild,e=document.activeElement,warning=byId('record-warning').getBoundingClientRect();
      return {focused:e.id||e.tagName,inside:guide.contains(e),visible:e.matches(':focus-visible'),outline:getComputedStyle(e).outlineWidth,
        scroll:s.scrollHeight-s.clientHeight,overflow:s.scrollWidth-s.clientWidth,warningFits:warning.left>=0&&warning.right<=innerWidth};
    });
    await key('PageDown');await page.waitForTimeout(400);
    const scroll=await page.locator('#guide>div').evaluate(e=>e.scrollTop);
    await key('Tab');const next=await readFocus();
    const buttonVisible=await page.locator('#dismiss').evaluate(e=>{
      const b=e.getBoundingClientRect(),p=e.parentElement.getBoundingClientRect();
      return e.matches(':focus-visible')&&b.bottom<=p.bottom+1&&b.top>=p.top-1;
    });
    await key('Shift+Tab');const prev=await readFocus();
    await key('Escape');const closed=await page.locator('#guide').isHidden();
    console.log({width,height,zoom,metrics,scroll,next,prev,closed,buttonVisible});
    assert(metrics.inside && metrics.visible && parseFloat(metrics.outline)>=2);
    assert.equal(metrics.overflow,0);assert(metrics.warningFits);
    if (zoom) assert(metrics.scroll>0 && scroll>0);
    assert.equal(next,'dismiss');assert(buttonVisible);
    assert.equal(prev,metrics.focused);assert(closed);assert.equal(await readFocus(),'tips');
    assert.equal(await dialog.count(),0);
    assert(await trigger.evaluate(e=>e===document.activeElement));
    await key('Enter');await key('Shift+Tab');assert.equal(await readFocus(),'dismiss');
    await key('Tab');assert.equal(await readFocus(),metrics.focused);
    assert.equal(await page.locator('#guide>div').evaluate(e=>e.scrollTop),0);
    await key('Tab');await key('Enter');assert.equal(await readFocus(),'tips');
    assert(await page.locator('#guide').isHidden());
    assert(!await page.locator('#glcanvas').evaluate(e=>e.inert));
    await page.locator('#tips').click();
    await page.locator('#dismiss').click();
    assert.equal(await readFocus(),'tips');
    await key('Enter');
    await page.evaluate(()=>closeGuide(false));
    assert(!await page.locator('#menu-tools').evaluate(e=>e.inert));
    assert(!await page.locator('#glcanvas').evaluate(e=>e.inert));
    assert.deepEqual(errors,[]);
  }finally{await context.close()}
}
(async()=>{
  const b=await chromium.launch({channel:process.env.RENDER_BROWSER||'msedge',args:['--mute-audio']});
  let passed=0;
  try{
    for(const [width,height,zoom] of [[1120,700,false],[568,320,true],[320,568,true]]){
      try{await check(b,width,height,zoom);++passed}catch(e){console.error(e.message);process.exitCode=1}
    }
    console.log(passed+'/3 passed');
  }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
