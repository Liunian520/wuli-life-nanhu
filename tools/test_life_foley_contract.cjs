// New ordinary-life cues intentionally reuse the already verified bridge.
const assert=require('node:assert/strict'),fs=require('node:fs');
const rust=fs.readFileSync(require.resolve('../src/music/life_foley.rs'),'utf8');
const js=fs.readFileSync(require.resolve('../web/controls.js'),'utf8');
const known=js.match(/const roamingLengths = new Set\(\[([^\]]+)\]\)/);assert(known);
const accepted=new Set(known[1].split(',').map(Number));
const counts=[...rust.matchAll(/Self::(Photo|Leaf|Meal|Parcel|Stamp) => ([0-9_]+),/g)].map(m=>[m[1],Number(m[2].replaceAll('_',''))]);
assert.equal(counts.length,5);for(const [kind,count] of counts)assert(accepted.has(count),`${kind} ${count} missing from bridge`);
assert.equal(new Set(counts.map(x=>x[1])).size,5);
console.log('PASS all five distinct life PCM lengths are accepted by existing unchanged roaming bridge',JSON.stringify(counts));
