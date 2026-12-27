// Isolated launcher and worker checks. No production writes or browser profile.
const assert = require('node:assert/strict'), fs = require('node:fs'), path = require('node:path');
const vm = require('node:vm');
const {chromium} = require('playwright');
const origin = 'https://app.liunianai.cn', root = origin + '/nanhu/';
const js = fs.readFileSync(path.resolve(__dirname,'../server/current-v1.js'),'utf8');
const html = path.resolve(__dirname,'../server/nanhu-entry.html');
const a='123456789abcdef0', b='3210987654abcdef';
(async()=>{
  let current = a, handler;
  const worker = {location:new URL(root+'current-v1.js'), AbortController, setTimeout, clearTimeout, URL, Response,
    fetch: async (url,options)=>{
      assert.equal(url,'/nanhu-session.php');
      assert.equal(options.method,'POST');
      assert.equal(options.cache,'no-store');
      assert.deepEqual(JSON.parse(options.body), {op:'version'});
      return Response.json({current});
    }, self:{addEventListener(type,f){if(type==='fetch')handler=f;}}};
  vm.runInNewContext(js,worker);
  const request = (url,mode='navigate')=>{
    let response;
    handler({request:{url,method:'GET',mode},respondWith(r){response=r;}});
    return response;
  };
  for(const url of [root+'nanhu.wasm',root+a+'/',origin+'/nanhu-session.php',origin+'/apps/',root+'prefix']) assert.equal(request(url),undefined);
  assert.equal(request(root,'cors'),undefined);
  for(current of [a,b]) {
    for (const url of [root,root+'index.html',root+'?v=old']) {
      assert.equal((await request(url)).headers.get('location'),root+current+'/');
    }
  }
  current='../bad';
  assert.equal((await request(root)).status,503);
  const browser=await chromium.launch({channel:process.env.BROWSER_CHANNEL||'msedge'});
  try {
    const ctx=await browser.newContext();
    let calls=0;
    await ctx.route('**/*',route=>{
      const url=route.request().url();
      if(url===root)return route.fulfill({path:html});
      if(url===root+'current-v1.js')return route.fulfill({body:js,contentType:'application/javascript'});
      if(url===origin+'/nanhu-session.php'){calls++;return route.fulfill({json:{current}});}
      if([root+a+'/',root+b+'/'].includes(url))return route.fulfill({body:'ok',contentType:'text/html'});
      return route.abort();
    });
    const page=await ctx.newPage();
    await page.goto(root);
    await page.getByRole('button').waitFor();
    current=a;
    await page.getByRole('button').click();
    await page.waitForURL(root+a+'/');
    current=b;
    await page.goto(root);
    await page.waitForURL(root+b+'/');
    assert.equal(calls,3);
    current='invalid';
    await page.goto(root);
    await page.getByRole('button').waitFor();
    await ctx.setOffline(true);
    await page.waitForFunction(()=>!navigator.onLine);
    current=a;
    await ctx.setOffline(false);
    await page.waitForURL(root+a+'/');
    assert.equal(calls,5);
    console.log('PASS stable launcher, retry, release change, scoped worker and invalid target');
  } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
