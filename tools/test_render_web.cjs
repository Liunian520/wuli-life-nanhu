// Optional local harness for --features frame-benchmark. See RENDERING.md.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require('playwright');

function instrument() {
  const qa = window.renderQA = { log: [], frames: {}, shaders: 0, programs: 0, errors: [] };
  window.addEventListener('webglcontextlost', () => qa.errors.push('lost WebGL context'), true);
  for (const api of [WebGLRenderingContext, WebGL2RenderingContext]) {
    const p = api.prototype;
    const compile = p.compileShader;
    const link = p.linkProgram;
    p.compileShader = function(shader) {
      compile.call(this, shader);
      qa.shaders++;
      if (!this.getShaderParameter(shader, this.COMPILE_STATUS)) qa.errors.push(this.getShaderInfoLog(shader));
    };
    p.linkProgram = function(program) {
      link.call(this, program);
      qa.programs++;
      if (!this.getProgramParameter(program, this.LINK_STATUS)) qa.errors.push(this.getProgramInfoLog(program));
    };
  }
  // Copy the actual framebuffer during warmup, before the browser composites
  // translucent HUD pixels over another frame or clears the canvas.
  let capture;
  for (const kind of ['info', 'log']) {
    const original = console[kind];
    console[kind] = function(...args) {
      const line = args.join(' ');
      if (/NANHU_|campus parts=/.test(line)) qa.log.push(line);
      const key = line.match(/NANHU_CAPTURE (\w+)/);
      if (key) capture = key[1];
      if (capture === 'walk' && typeof wasm_memory !== 'undefined') {
        qa.walkBytes = wasm_memory.buffer.byteLength;
      }
      original.apply(this, args);
    };
  }
  const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = callback => raf(time => {
    callback(time);
    if (!capture) return;
    qa.frames[capture] = document.getElementById('glcanvas').toDataURL().split(',')[1];
    capture = null;
  });
}

async function run() {
  const [url, output, profile = 'normal'] = process.argv.slice(2);
  assert(url && output && ['normal', 'small', 'reference', 'mirrors'].includes(profile),
    'usage: node tools/test_render_web.cjs URL OUTPUT [normal|small|reference|mirrors]');
  const source = new URL(url);
  assert(['localhost', '127.0.0.1'].includes(source.hostname));
  const browser = await chromium.launch({ channel: process.env.RENDER_BROWSER || 'msedge' });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', msg => {
      if (msg.type() === 'error' || /already deleted texture|GL_INVALID/.test(msg.text())) errors.push(msg.text());
    });
    await page.route('**/*', route => new URL(route.request().url()).origin === source.origin
      ? route.continue() : route.abort());
    await page.addInitScript(instrument);
    await page.goto(url);
    const scenes = profile === 'mirrors' ? ['rain', 'rear', 'wetbike', 'dive'] : ['walk', 'drive', 'bird', 'turn'];
    await page.waitForFunction(last => window.renderQA.log.some(s => s.includes('NANHU_BENCH ' + last + ' ')),
      scenes.at(-1), { timeout: 180000 });
    const { frames, ...report } = await page.evaluate(() => {
      const canvas = document.getElementById('glcanvas');
      const gl = canvas.getContext('webgl') || canvas.getContext('webgl2');
      const debug = gl.getExtension('WEBGL_debug_renderer_info');
      return { ...window.renderQA, glError: gl.getError(), version: gl.getParameter(gl.VERSION),
        renderer: debug && gl.getParameter(debug.UNMASKED_RENDERER_WEBGL),
        wasmBytes: typeof wasm_memory === 'undefined' ? null : wasm_memory.buffer.byteLength };
    });
    report.errors.push(...errors);
    fs.mkdirSync(output, { recursive: true });
    const json = JSON.stringify(report, null, 2);
    fs.writeFileSync(path.join(output, 'report.json'), json);
    console.log(json);
    for (const key of scenes) {
      assert(report.log.some(s => s.includes('NANHU_BENCH ' + key + ' ') && s.includes('1280x720')));
      const png = Buffer.from(frames[key], 'base64');
      assert.equal(png.readUInt32BE(16), 1280);
      assert.equal(png.readUInt32BE(20), 720);
      fs.writeFileSync(path.join(output, key + '.png'), png);
    }
    assert.deepEqual(report.errors, []);
    assert.equal(report.glError, 0);
    assert(report.shaders > 0 && report.programs > 0);
    const rows = report.log.filter(s => s.includes('NANHU_MAP '));
    if (profile === 'reference') return assert.equal(rows.length, 0);
    assert(rows.length > 0);
    for (const row of rows) {
      const bytes = Number(row.match(/bytes=(\d+)/)[1]);
      assert(bytes > 0 && bytes <= (profile === 'small' ? 64 : 128) * 1024 ** 2);
    }
    assert.equal(rows.some(s => /fallback=[1-9]/.test(s)), profile === 'small');
    if (profile === 'small') {
      // Streaming the overflow must not consume the entire 64 MiB saved
      // by halving the GPU budget in retained WASM staging allocations.
      assert(report.walkBytes > 0 && report.wasmBytes - report.walkBytes < 64 * 1024 ** 2,
        'oversized fallback staging buffers');
    }
  } finally {
    await browser.close();
  }
}
run().catch(e => { console.error(e); process.exitCode = 1; });
