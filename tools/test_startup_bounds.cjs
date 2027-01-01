// Ordinary startup resource functions from the actual loader, with controlled streams.
// No admission, session, special assets or real network calls are executed here.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),crypto=require('node:crypto'),zlib=require('node:zlib');
const baseline=process.argv[2]==='--baseline';const source=fs.readFileSync(baseline?path.resolve(process.argv[3]):require.resolve('../web/delivery.js'),'utf8');
const code=source.slice(source.indexOf('  async function verify('),source.indexOf('  function get(name,'));assert(code.length>0);
const good=Buffer.from('ordinary startup');const hash=crypto.createHash('sha256').update(good).digest('hex');
const split=bytes=>{const n=Math.ceil(bytes.length/3);return [bytes.subarray(0,n),bytes.subarray(n,2*n),bytes.subarray(2*n)];};
const fileFor=(zip,size=good.length)=>({hash,size,compressed:zip.length,parts:['p0','p1','p2']});
function setup(file,fetcher,cacheFactory){
 const stats={raw:0,aborted:[],reads:{},cancels:[],arrayBuffers:[],deleted:[]};
 class TrackedResponse extends Response {async arrayBuffer(){const b=await super.arrayBuffer();stats.arrayBuffers.push(b.byteLength);return b;}}
 function response(name,chunks){let i=0;return new TrackedResponse(new ReadableStream({pull(ctrl){if(i>=chunks.length)return ctrl.close();const chunk=Uint8Array.from(chunks[i++]);stats.reads[name]=(stats.reads[name]||0)+chunk.byteLength;ctrl.enqueue(chunk);},cancel(){stats.cancels.push(name);}},{highWaterMark:0}));}
 function pending(name,signal){return new Promise((_,reject)=>{signal.addEventListener('abort',()=>{stats.aborted.push(name);reject(Error('aborted'));},{once:true});if(signal.aborted){stats.aborted.push(name);reject(Error('aborted'));}});}
 const fetch=(url,options)=>{const name=url.slice(2);if(name==='nanhu.wasm')stats.raw++;return fetcher({name,options,response,pending,TrackedResponse,stats});};
 const store=cacheFactory?.({stats,response,TrackedResponse});
 const context={files:{'nanhu.wasm':file},location:{origin:'http://local.test'},cacheName:'unit-test',caches:{open:async()=>{if(!store)throw Error('unavailable');return store;}},crypto:crypto.webcrypto,Uint8Array,Blob,Response:TrackedResponse,ReadableStream,DecompressionStream,AbortController,fetch,navigator:{},performance,show(){},progress:{},setTimeout,clearTimeout};
 const api=vm.runInNewContext(code+'\n({network,retrieve})',context);
 return {api,stats,response,pending};
}
async function run(){
 const zip=zlib.gzipSync(good),parts=split(zip);
 const ordinary=(args)=>args.name==='nanhu.wasm'?args.response('raw',[good]):args.response(args.name,[parts[Number(args.name.slice(1))]]);
 let x=setup(fileFor(zip),ordinary);let out=await x.api.network('nanhu.wasm',fileFor(zip),false,new AbortController().signal);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.raw,0);
 // A failed parallel request must immediately cancel still-pending siblings.
 x=setup(fileFor(zip),a=>a.name==='p0'?new a.TrackedResponse('',{status:404}):a.name==='nanhu.wasm'?a.response('raw',[good]):a.pending(a.name,a.options.signal));
 out=await x.api.network('nanhu.wasm',fileFor(zip),false,new AbortController().signal);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.raw,1);assert.equal(x.stats.aborted.length,baseline?0:2);console.log('Sibling aborts after part failure:',x.stats.aborted.length);
 // Aggregate bytes exceed the declared compressed size, although the old stream
 // happens to decode to the correct SHA. Candidate must fall back immediately.
 const shortManifest={...fileFor(zip),compressed:zip.length-1};
 x=setup(shortManifest,ordinary);out=await x.api.network('nanhu.wasm',shortManifest,false,new AbortController().signal);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.raw,baseline?0:1);console.log('Raw fallback after compressed size overflow:',x.stats.raw);
 // Oversized decompressed stream: the old code materializes it all first.
 const oversized=zlib.gzipSync(Buffer.alloc(131072,88)),oversizedParts=split(oversized),bigFile=fileFor(oversized);
 x=setup(bigFile,a=>a.name==='nanhu.wasm'?a.response('raw',[good]):a.response(a.name,[oversizedParts[Number(a.name.slice(1))]]));
 out=await x.api.network('nanhu.wasm',bigFile,false,new AbortController().signal);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.raw,1);assert.equal(x.stats.arrayBuffers.includes(131072),baseline);console.log('Oversized decoded arrayBuffer allocation observed:',x.stats.arrayBuffers.includes(131072));
 // A raw fallback stream exceeds the size in the third of four chunks.
 x=setup(fileFor(zip),a=>a.response('raw',[Buffer.alloc(8),Buffer.alloc(8),Buffer.alloc(8),Buffer.alloc(8)]));
 await assert.rejects(x.api.network('nanhu.wasm',fileFor(zip),true,new AbortController().signal));assert.equal(x.stats.reads.raw,baseline?32:24);if(!baseline)assert(x.stats.cancels.includes('raw'));console.log('Raw bytes read before rejection:',x.stats.reads.raw);
 // A cache stream errors. A full disk prevents optional cache rewrite;
 // only the exact current-hash entry should be deleted on the failure path.
 const cacheFile={...fileFor(zip),parts:[],compressed:0};
 x=setup(cacheFile,a=>a.response('raw',[good]),({stats,TrackedResponse})=>({match:async()=>new TrackedResponse(new ReadableStream({start(c){c.error(Error('bad cache stream'));}})),delete:async key=>stats.deleted.push(key),put:async()=>{throw Error('quota');},keys:async()=>[]}));
 out=await x.api.retrieve('nanhu.wasm',false);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.deleted.length,baseline?0:1);if(!baseline)assert.equal(x.stats.deleted[0],'http://local.test/nanhu/cache/nanhu.wasm/'+hash);console.log('Exact failed cache key deletions:',x.stats.deleted.length);
 if(!baseline){
   // A bounded valid warm cache is still a zero-download success.
   x=setup(fileFor(zip),()=>{throw Error('warm cache should not fetch');},({response})=>({match:async()=>response('cache',[good]),delete:async()=>{throw Error('valid cache must stay');}}));
   out=await x.api.retrieve('nanhu.wasm',false);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.raw,0);
   // Overflowing warm hit is bounded and deleted, and an identical-length wrong hash still fails.
   x=setup(fileFor(zip),ordinary,({stats,response})=>({match:async()=>response('cache',[Buffer.alloc(8),Buffer.alloc(8),Buffer.alloc(8),Buffer.alloc(8)]),delete:async key=>stats.deleted.push(key),put:async()=>{},keys:async()=>[]}));
   out=await x.api.retrieve('nanhu.wasm',false);assert.deepEqual(Buffer.from(out),good);assert.equal(x.stats.reads.cache,24);assert.equal(x.stats.deleted.length,1);
   x=setup(fileFor(zip),a=>a.response('wronghash',[Buffer.alloc(good.length,17)]));await assert.rejects(x.api.network('nanhu.wasm',fileFor(zip),true,new AbortController().signal));
   // An outer cancellation must never be mistaken for CDN failure requiring raw data.
   x=setup(fileFor(zip),a=>a.pending(a.name,a.options.signal));const outer=new AbortController();const result=x.api.network('nanhu.wasm',fileFor(zip),false,outer.signal);outer.abort();await assert.rejects(result);assert.equal(x.stats.raw,0);assert.equal(x.stats.aborted.length,3);
   console.log('PASS legal compressed/raw/warm cache, exact SHA/length, bounded bad cache, outer abort without fallback');
 }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
