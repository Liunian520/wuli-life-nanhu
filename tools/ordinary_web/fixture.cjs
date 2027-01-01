'use strict';
// Shared isolated, local-only public-preview fixture.
// No source archive, account, real browser profile, media, or output overwrite.
const assert = require('node:assert/strict');
const fs = require('node:fs'), path = require('node:path'), http = require('node:http');
const { chromium } = require('playwright'); const {createHash}=require('node:crypto');
const ASSETS = new Map([
  ['index.html', 'text/html; charset=utf-8'], ['touch.css', 'text/css'],
  ['touch.js', 'application/javascript'], ['delivery.js', 'application/javascript'],
  ['controls.js', 'application/javascript'], ['mq_js_bundle.js', 'application/javascript'],
  ['nanhu.wasm', 'application/wasm']
]);
const media = /\.(?:mp3|ogg|oga|wav|flac|m4a|aac|mp4|webm|midi?)$/i;
function fixture(kind) {
  assert(process.argv.length===3, 'usage: node tools/test_ordinary_web.cjs <local public web preview dir> [suite]');
  const root = fs.realpathSync(path.resolve(process.argv[2]));
  assert(fs.statSync(root).isDirectory(), 'preview must be a directory');
  const files = new Map();
  for (const [name,type] of ASSETS) {
    const file = path.join(root,name);
    const st = fs.lstatSync(file);
    assert(st.isFile() && !st.isSymbolicLink() && fs.realpathSync(file)===file, 'preview asset must be a local regular file');
        const limit=name==='nanhu.wasm'?96*1024*1024:2*1024*1024;
    assert(st.size>0 && st.size<=limit,'unexpected preview asset size');
    // Freeze a bounded private in-memory snapshot before the browser launches.
    const data=fs.readFileSync(file),after=fs.lstatSync(file);
    assert(after.isFile()&&!after.isSymbolicLink()&&fs.realpathSync(file)===file
      &&data.length===st.size&&after.size===st.size&&after.mtimeMs===st.mtimeMs,
      'preview asset changed during snapshot');
    files.set(name,{data,type});
  }
  const stats = {media:0,foreign:0,requests:0};
  const server=http.createServer((req,res)=>{
    const u=new URL(req.url,'http://127.0.0.1');
    const name=u.pathname.slice(1)||'index.html';
    if(media.test(name)){stats.media++;return res.writeHead(403).end();}
    const row=files.get(name);
    if(req.method!=='GET'||!row)return res.writeHead(404).end();
    if(req.headers.host !== '127.0.0.1:'+server.address().port)return res.writeHead(403).end();
    res.writeHead(200,{'Content-Type':row.type,'Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});
    res.end(row.data);
  });
  async function route(ctx,origin) {
    const allowed=new URL(origin).origin;
    assert(/^http:\/\/127\.0\.0\.1:\d+$/.test(allowed),'only fixture loopback allowed');
    await ctx.route('**/*',r=>{
      const req=r.request(),u=new URL(req.url());
      if(media.test(u.pathname)||req.resourceType()==='media'){stats.media++;return r.abort();}
      // External optional cloud lookups are blocked at route, before network.
      if(u.origin!==allowed){stats.foreign++;return r.abort();}
      stats.requests++;
      return r.continue();
    });
    assert.equal(typeof ctx.routeWebSocket,'function','Playwright with WebSocket routing required');
    await ctx.routeWebSocket('**/*',ws=>{stats.foreign++;ws.close();});
  }
  // Nature ambience is enabled only for ordinary sightseeing/daily play.
  async function installOrdinaryWitness(page) {
    await page.addInitScript(() => {
      window.ordinaryWitness=0;
      const instantiate=WebAssembly.instantiate;
      WebAssembly.instantiate=function(mod,imports) {
        const own=imports?.env?.nanhu_ambient_play;
        if(own) imports.env.nanhu_ambient_play=function(...args) {
          const result=own.apply(this,args);
          if(document.querySelector('#glcanvas')?.dataset.mode==='playing') window.ordinaryWitness++;
          return result;
        };
        return instantiate.apply(this,arguments);
      };
    });
  }
  async function requireOrdinary(page) {
    await page.waitForFunction(()=>window.ordinaryWitness>0,undefined,{timeout:10000});
  }
  async function launch() {
    const channel=process.env.RENDER_BROWSER||'msedge';
    assert(['msedge','chrome','chromium'].includes(channel),'unsupported test browser');
    return chromium.launch({channel,args:['--mute-audio','--disable-background-networking',
      '--disable-component-update','--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1']});
  }
  function check(){assert.equal(stats.media,0,'recorded media requested');console.log('Local request policy', JSON.stringify(stats));console.log('Preview WASM SHA256',createHash('sha256').update(files.get('nanhu.wasm').data).digest('hex'));}
  return {server,route,launch,check,stats,installOrdinaryWitness,requireOrdinary};
}
module.exports={fixture};
