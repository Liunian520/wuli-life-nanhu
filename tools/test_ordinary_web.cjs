'use strict';
// Five separate ordinary public-preview contracts. No compilation or upload.
const path=require('node:path'), fs=require('node:fs'), {spawnSync}=require('node:child_process');
const suites=['ambient','photo','menu','paper','rain'];
if(process.argv.length<3||process.argv.length>4||!suites.includes(process.argv[3]||'photo')){
  console.error('Usage: node tools/test_ordinary_web.cjs <local public web dir> [photo|menu|ambient|paper|rain]');process.exit(2);
}
let root;
try{root=fs.realpathSync(path.resolve(process.argv[2]));}catch{console.error('Preview directory unavailable');process.exit(2);}
for(const name of process.argv[3]?[process.argv[3]]:suites){
  console.log('=== Ordinary '+name+' ===');
  const res=spawnSync(process.execPath,[path.join(__dirname,'ordinary_web',name+'.cjs'),root],{stdio:'inherit',timeout:180_000});
  if(res.error||res.status!==0){console.error('FAILED ordinary '+name);process.exit(1);}
}
console.log('PASS selected ordinary Web regression contracts');
