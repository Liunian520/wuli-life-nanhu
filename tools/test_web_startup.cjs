// Run after copying the locked Standard WASM build into web/ as in README.
const assert = require('node:assert/strict');
const {createHash} = require('node:crypto');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const {pathToFileURL} = require('node:url');
const {chromium} = require('playwright');
const root = path.join(__dirname, '..', 'web');
const sha = b => createHash('sha256').update(b).digest('hex');
const expected = sha(fs.readFileSync(path.join(root, '../target/wasm32-unknown-unknown/release/nanhu.wasm')));
const types = {css:'text/css', html:'text/html', js:'application/javascript', wasm:'application/wasm'};
const output = process.argv[2];

async function run(browser, name) {
  const file = name === 'file';
  const missing = name.startsWith('missing');
  let requests = 0;
  const server = http.createServer((req,res) => {
    const url = new URL(req.url, 'http://localhost');
    const key = url.pathname === '/' ? 'index.html' : url.pathname.slice(1);
    const mime = types[path.extname(key).slice(1)];
    const wasm = key === 'nanhu.wasm';
    if (wasm) requests++;
    res.setHeader('Cache-Control', 'no-store');
    // Don't request, copy or serve local music. The game treats it as optional.
    if (key.endsWith('.mp3')) {res.writeHead(204).end();return;}
    if ((wasm && missing) || !mime || !/^[\w.-]+$/.test(key) || !fs.existsSync(path.join(root,key))) {
      res.writeHead(404, {'Content-Type':'text/plain'}).end('Not found');
      return;
    }
    res.writeHead(200, {'Content-Type':mime});
    fs.createReadStream(path.join(root,key)).pipe(res);
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const origin = 'http://127.0.0.1:' + server.address().port;
  const ctx = await browser.newContext({serviceWorkers:'block',viewport:{width:1280,height:720}});
  try {
    const p = await ctx.newPage(), errors = [];
    p.on('console', m => { if (m.type() === 'error') errors.push({text:m.text(),path:m.location().url.split('?')[0]}); });
    p.on('pageerror', e => errors.push(e.message));
    await p.route('**/*', r => {
      const url = new URL(r.request().url());
      return (file ? url.protocol === 'file:' : url.origin === origin) ? r.continue() : r.abort();
    });
    if (name.endsWith('-fallback')) {
      await p.addInitScript(() => { WebAssembly.compileStreaming = undefined; });
    }
    // Chromium's default inspector buffer is smaller than the standalone WASM.
    const cdp = await ctx.newCDPSession(p);
    await cdp.send('Network.enable',{maxTotalBufferSize:96<<20,maxResourceBufferSize:48<<20});
    await cdp.send('Network.setCacheDisabled',{cacheDisabled:true});
    const received = !file && !missing && new Promise((resolve,reject) => {
      let id;
      cdp.on('Network.responseReceived', e=>{
        if(new URL(e.response.url).pathname === '/nanhu.wasm') id=e.requestId;
      });
      cdp.on('Network.loadingFinished',e=>{
        if(e.requestId===id) cdp.send('Network.getResponseBody',{requestId:id}).then(resolve,reject);
      });
    });
    const network = !file && p.waitForResponse(r => new URL(r.url()).pathname === '/nanhu.wasm');
    await p.goto(file ? pathToFileURL(path.join(root,'index.html')).href : origin + '/');
    const response = await network;
    const result = {name,requests};
    if (response) {
      result.status = response.status();
      result.path = new URL(response.url()).pathname + new URL(response.url()).search;
      assert.equal(result.status,missing ? 404 : 200);
      assert.equal(response.fromServiceWorker(),false);
      if (!missing) {
        const {body,base64Encoded} = await received;
        assert(base64Encoded);
        const bytes = Buffer.from(body,'base64');
        result.bytes = bytes.length;
        result.sha256 = sha(bytes);
        assert.equal(result.sha256,expected);
      }
    }
    if (missing) {
      await p.waitForFunction(() => document.querySelector('#message').innerText.includes('失败'),
        null,{timeout:2500}).catch(()=>{});
    } else if (!file) {
      await p.waitForSelector('#glcanvas[data-mode="menu"]',{timeout:60000});
    }
    const read = () => p.evaluate(() => {
      const message = document.querySelector('#message');
      return {mode:document.querySelector('#glcanvas').dataset.mode || null,
        message:message.innerText, visible:message.getBoundingClientRect().height > 0 &&
          getComputedStyle(message).visibility === 'visible' && Number(getComputedStyle(message).opacity)>0};
    });
    result.player = await read();
    if (missing || file) {
      await p.evaluate(() => window.dispatchEvent(new Event('blur')));
      result.afterBlur = await read();
      result.animation = await p.locator('#message').evaluate(el=>getComputedStyle(el,'::after').animationName);
    }
    result.errors = errors;
    console.log(JSON.stringify(result));
    if (output) {
      fs.mkdirSync(output,{recursive:true});
      await p.screenshot({path:path.join(output,name+'.png')});
    }
    assert.equal(requests,file ? 0 : 1);
    if (missing || file) {
      assert(result.player.visible);
      assert.match(result.player.message,file ? /通过网页服务器打开/ : /加载失败.*刷新/);
      assert.deepEqual(result.afterBlur,result.player);
      assert.equal(result.animation,'none');
    } else {
      assert.equal(result.player.mode,'menu');
      assert(!result.player.visible);
      assert(errors.every(e=>e.path === 'https://app.liunianai.cn/api/v1/app/bootstrap'));
    }
  } finally {
    await ctx.close();
    server.close();
  }
}

(async()=>{
  const browser = await chromium.launch({channel:process.env.RENDER_BROWSER || 'msedge',headless:true,args:['--mute-audio']});
  try {
    for (const name of ['normal','missing','missing-fallback','file']) await run(browser,name);
  } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
