// Real bridge code with a lightweight GL mock: object table lifetime, not a GPU benchmark.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const baseline=process.argv[2]==='--baseline';
const filename=baseline?path.resolve(process.argv[3]):require.resolve('../web/mq_js_bundle.js');
const canvas={focus(){},addEventListener(){},style:{}};
const ctx={console,document:{querySelector:()=>canvas,addEventListener(){}},window:{addEventListener(){}},navigator:{}};
vm.runInNewContext(fs.readFileSync(filename,'utf8'),ctx);
const ids=new Uint32Array(16);ctx.wasm_memory={buffer:ids.buffer};
const {GL,importObject:{env}}=ctx;
const live=new Map();const calls={begin:0,end:0};
function create(type){const item={type};live.set(item,type);return item;}
function erase(item,type){assert.equal(live.get(item),type);assert(live.delete(item));}
const mock={
 createTexture:()=>create('texture'),deleteTexture:o=>erase(o,'texture'),bindTexture:(_,o)=>assert(o===null||live.get(o)==='texture'),
 createFramebuffer:()=>create('framebuffer'),deleteFramebuffer:o=>erase(o,'framebuffer'),bindFramebuffer:(_,o)=>assert(o===null||live.get(o)==='framebuffer'),
 createRenderbuffer:()=>create('renderbuffer'),deleteRenderbuffer:o=>erase(o,'renderbuffer'),bindRenderbuffer:(_,o)=>assert(o===null||live.get(o)==='renderbuffer'),
 createShader:()=>create('shader'),deleteShader:o=>erase(o,'shader'),
 createQuery:()=>create('query'),deleteQuery:o=>erase(o,'query'),beginQuery:(_,o)=>{assert.equal(live.get(o),'query');calls.begin++;},endQuery:()=>{calls.end++;},getQueryObject:()=>4294967313,
};ctx.gl=mock;
let last=0;
function increasing(id){assert(id>last,`nonmonotonic/stale alias ${id} <= ${last}`);last=id;return id;}
const cases=[['textures','Texture','texture'],['framebuffers','Framebuffer','framebuffer'],['renderbuffers','Renderbuffer','renderbuffer'],['shaders','Shader','shader'],['timerQueries','Query','query']];
const pinned={};const results=[];
for(const [table,singular,type] of cases){
 const plural=singular==='Query'?'Queries':singular+'s';
 const gen=()=>{if(singular==='Shader')return increasing(env.glCreateShader(35633));env['glGen'+plural](1,0);return increasing(ids[0]);};
 const del=id=>{if(singular==='Shader')env.glDeleteShader(id);else{ids[0]=id;env['glDelete'+plural](1,0);}};
 const keep=gen();pinned[table]=keep;
 if(singular==='Texture'||singular==='Framebuffer'||singular==='Renderbuffer'){
   const target={Texture:3553,Framebuffer:36160,Renderbuffer:36161}[singular];
   env['glBind'+singular](target,0);env['glBind'+singular](target,keep);env['glBind'+singular](target,0);
 }
 // IDs from a different namespace do not affect any live object.
 if(table!=='textures' && !(baseline && singular==='Query')) {del(pinned.textures);assert(GL.textures[pinned.textures]);}
 let firstError=null,errors=0;
 for(let i=0;i<5000;i++){
   const id=gen();
   try{del(id);if(i%500===0)del(id);}catch(e){if(!baseline||singular!=='Query')throw e;errors++;firstError ||= String(e);}
   assert(GL[table][keep]);
 }
 const keys=Object.keys(GL[table]).length, active=Object.values(GL[table]).filter(Boolean).length;
 results.push({table,keys,active,errors,firstError});
 if(baseline){assert(keys>5000);if(singular==='Query'){assert.equal(errors,5000);assert.match(firstError,/textures is not defined/);assert.equal(active,5001);}else assert.equal(active,1);}
 else{assert.equal(keys,2,'only zero sentinel + pinned object');assert.equal(active,1);assert.equal(errors,0);assert.equal(GL[table][0],null);}
}
for(const row of results)console.log(JSON.stringify(row));
if(!baseline){
 // Exact WASM ABI n + address: two query IDs, and duplicate delete.
 env.glGenQueries(2,4);const [a,b]=ids.slice(1,3);increasing(a);increasing(b);assert(GL.timerQueries[a]&&GL.timerQueries[b]);
 env.glBeginQuery(35007,a);env.glEndQuery(35007);env.glGetQueryObjectui64v(a,34918,16);assert.equal(ids[4],17);assert.equal(ids[5],1);
 env.glDeleteQueries(2,4);env.glDeleteQueries(2,4);assert.equal(GL.timerQueries[a],undefined);assert.equal(GL.timerQueries[b],undefined);
 // No WebGL1 timer extension: all calls return zero/no-op, no bogus live record.
 ctx.gl={};env.glGenQueries(2,4);assert.equal(ids[1],0);assert.equal(ids[2],0);
 env.glBeginQuery(35007,0);env.glEndQuery(35007);env.glGetQueryObjectiv(0,34918,16);assert.equal(ids[4],0);env.glGetQueryObjectui64v(0,34918,16);assert.equal(ids[5],0);env.glDeleteQueries(2,4);
 // WebGL2 core-query result path and unsupported timer target.
 let extension=false;ctx.gl={...mock,getQueryObject:undefined,getQueryParameter:()=>4294967313,getExtension:()=>extension?{}:null};
 env.glGenQueries(1,4);const q=ids[1];increasing(q);const prior=calls.begin;
 env.glBeginQuery(35007,q);env.glEndQuery(35007);env.glGetQueryObjectiv(q,34918,16);assert.equal(calls.begin,prior);assert.equal(ids[4],0);
 env.glBeginQuery(35887,q);env.glEndQuery(35887);env.glGetQueryObjectui64v(q,34918,16);assert.equal(calls.begin,prior+1);assert.equal(ids[4],17);assert.equal(ids[5],1);
 extension=true;env.glBeginQuery(35007,q);env.glEndQuery(35007);assert.equal(calls.begin,prior+2);env.glDeleteQueries(1,4);
 // Failed shader creation must not leave a null handle entry or advance IDs.
 ctx.gl={...mock,createShader:()=>null};const before=GL.counter;assert.equal(env.glCreateShader(35633),0);assert.equal(GL.counter,before);
 console.log('PASS monotonic IDs, zero sentinel, duplicate/wrong-class deletion, query ABI and WebGL1/2/absent support');
}
