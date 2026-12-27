// Exercise the same WebGL handle table as the browser build without a GPU.
const assert = require('node:assert/strict');
const vm = require('node:vm');
const { readFileSync } = require('node:fs');

const canvas = { focus() {}, addEventListener() {}, style: {} };
const context = {
  console,
  document: { querySelector: () => canvas, addEventListener() {} },
  window: { addEventListener() {} },
  navigator: {},
};
vm.runInNewContext(readFileSync(require.resolve('../web/mq_js_bundle.js'), 'utf8'), context);
const live = new Set();
context.gl = {
  createBuffer() {
    const buffer = {};
    live.add(buffer);
    return buffer;
  },
  deleteBuffer(buffer) { assert(live.delete(buffer)); },
  createTexture() { return {}; },
};
const ids = new Uint32Array(8);
context.wasm_memory = { buffer: ids.buffer };
const { GL, importObject: { env } } = context;

env.glGenBuffers(1, 0);
const pinned = GL.buffers[ids[0]];
env.glGenBuffers(3, 4);
const limit = GL.buffers.length;
env.glDeleteBuffers(3, 4);
env.glDeleteBuffers(3, 4); // Duplicate deletion must not enqueue an ID twice.
env.glGenTextures(1, 16);
const texture = GL.textures[ids[4]];
for (let i = 0; i < 5000; ++i) {
  env.glGenBuffers(3, 4);
  assert.equal(new Set(ids.slice(0, 4)).size, 4);
  assert.equal(GL.buffers[ids[0]], pinned);
  assert.equal(live.size, 4);
  for (const id of ids.slice(1, 4)) assert(live.has(GL.buffers[id]));
  env.glDeleteBuffers(3, 4);
  assert.equal(live.size, 1);
}
assert.equal(GL.textures[ids[4]], texture);
assert.equal(GL.buffers.length, limit, 'eviction must not grow the WebGL buffer table');
env.glDeleteBuffers(1, 0);
assert.equal(live.size, 0);
console.log('Passed: bounded WebGL buffer table across 5000 eviction cycles');
