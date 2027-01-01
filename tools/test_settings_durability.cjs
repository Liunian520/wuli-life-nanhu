// Exact settings compaction functions from the web bridge, isolated synthetic
// storage/timers only. No user browser data, records, account or bank operations.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const baseline=process.argv[2]==='--baseline';const file=baseline?path.resolve(process.argv[3]):require.resolve('../web/controls.js');const s=fs.readFileSync(file,'utf8');
const code=s.slice(s.indexOf('      const defaults = 8 | (10 << 5);'),s.indexOf('      const journal = typeof window.crypto?.randomUUID'));assert(code.length>0);
const S='nanhu.settings.v1',R='nanhu.records.v1',G=S+'.guard.',P=S+'.pending.12345678.123e4567-e89b-42d3-a456-426614174000',P2=S+'.pending.12345679.123e4567-e89b-42d3-a456-426614174001',unknown=S+'.pending.future-format';
function fixture(seed,{deny=null,hidden=false,repair=null}={}){
 const storage={...seed};let timerId=0;const timers=new Map(),writeCalls=[],removeCalls=[];let denied=deny;
 Object.defineProperties(storage,{getItem:{value(k){repair?.(k,this);return Object.hasOwn(this,k)?this[k]:null;}},setItem:{value(k,v){writeCalls.push(k);if(denied?.(k))throw Error('quota');this[k]=String(v);}},removeItem:{value(k){removeCalls.push(k);delete this[k];}}});
 const context={storage,sets:writeCalls,removes:removeCalls,hidden,settingsKey:S,recordKey:R,crypto:{randomUUID:()=>''},performance:{timeOrigin:0,now:()=>0},setTimeout:fn=>{const id=++timerId;timers.set(id,fn);return id;},clearTimeout:id=>timers.delete(id),activeTimers:()=>timers.size,allow:()=>{denied=null;}};
 return vm.runInNewContext(`let window={localStorage:storage,navigator:{}},document={hidden},commitFailed=false,saveVisibility;function updateSaveWarning(){}function readRecords(){return null;}function mergeRecords(a){return a;}\n${code}\n({compact,flush,allow,state:()=>({activeTimers:activeTimers(),sets,removes,storage}),setHidden:v=>{document.hidden=v;saveVisibility?.();}})`,context);
}
const tick=()=>new Promise(r=>setImmediate(r));
(async()=>{
 let a=fixture({[S]:'broken',[G+31]:'340',[G+992]:'392',[R]:'[1,6123,9750]',unrelated:'keep'});a.compact(0,true);assert.equal(a.state().storage[S],baseline?'broken':'404');assert.equal(a.state().storage[R],'[1,6123,9750]');assert.equal(a.state().storage.unrelated,'keep');console.log('Restored primary from valid durable field guards:',!baseline);
 a=fixture({[S]:'328',[P]:'malformed',[unknown]:'future',[P2]:'328,340'});a.compact(0,true);assert.equal(a.state().storage[P],baseline?'malformed':undefined);assert.equal(a.state().storage[unknown],'future');assert.equal(a.state().storage[S],'340');console.log('Removed only malformed canonical own pending:',!baseline);
 a=fixture({[S]:'328',[G+31]:'bad',[G+992]:'392',[G+'999']:'future'});a.compact(0,true);assert.equal(a.state().storage[G+31],baseline?'bad':undefined);assert.equal(a.state().storage[G+992],'392');assert.equal(a.state().storage[G+'999'],'future');console.log('Removed malformed exact known guard only:',!baseline);
 a=fixture({[S]:'340',[G+31]:'340',[P]:'328,340'},{deny:k=>k===G+31});if(baseline){assert.throws(()=>a.compact(0,true),/quota/);assert.equal(a.state().storage[P],'328,340');}else{a.compact(0,true);assert.equal(a.state().storage[P],undefined);assert(!a.state().sets.includes(G+31));}console.log('Already durable identical guard commit succeeds:',!baseline);
 a=fixture({[S]:'328',[P]:'328,340'},{deny:()=>true,hidden:true});a.flush();await tick();assert.equal(a.state().activeTimers,baseline?1:0);assert.equal(a.state().storage[P],'328,340');console.log('Hidden failed flush active retry timers:',a.state().activeTimers);
 if(!baseline){
  a.allow();a.setHidden(false);await tick();assert.equal(a.state().storage[S],'340');assert.equal(a.state().storage[P],undefined);
  // A scheduled visible failure timer is canceled on hide, then resumes.
  a=fixture({[S]:'328',[P]:'328,340'},{deny:()=>true});a.flush();await tick();assert.equal(a.state().activeTimers,1);a.setHidden(true);assert.equal(a.state().activeTimers,0);assert.equal(a.state().storage[P],'328,340');a.allow();a.setHidden(false);await tick();assert.equal(a.state().storage[S],'340');assert.equal(a.state().storage[P],undefined);
  // Do not remove a corrected guard or a newly written valid guard, or invent a primary without evidence.
  a=fixture({[S]:'328',[G+31]:'bad',[P]:'328,340'});a.compact(0,true);assert.equal(a.state().storage[G+31],'340');
  let reads=0;a=fixture({[S]:'328',[G+31]:'bad'},{repair:(k,o)=>{if(k===G+31&&++reads===2)o[k]='340';}});a.compact(0,true);assert.equal(a.state().storage[G+31],'340');assert(!a.state().removes.includes(G+31));
  a=fixture({[G+31]:'bad',[unknown]:'future'});a.compact(0,true);assert.equal(a.state().storage[S],undefined);assert.equal(a.state().storage[unknown],'future');
  // A fallback without the cooperative lock must ignore but not remove a shared bad guard.
  a=fixture({[S]:'328',[G+31]:'bad',[P]:'malformed'});a.compact(0,false);assert.equal(a.state().storage[G+31],'bad');assert.equal(a.state().storage[P],undefined);
  // Actual interrupted commit with a valid edit never drops it before durable writes.
  a=fixture({[S]:'328',[P]:'328,340'},{deny:k=>k===S});assert.throws(()=>a.compact(0,true),/quota/);assert.equal(a.state().storage[P],'328,340');assert.equal(a.state().storage[G+31],'340');a.allow();a.compact(0,true);assert.equal(a.state().storage[S],'340');assert.equal(a.state().storage[G+31],'340');assert.equal(a.state().storage[P],undefined);
  console.log('PASS valid fields, unrelated keys/records unchanged, exact concurrent cleanup, partial durable commit, hidden pause and foreground resume');
 }
})().catch(e=>{console.error(e);process.exitCode=1;});
