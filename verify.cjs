// Optional C reference path is the build folder containing AsciiExport.exe.
const {execFileSync}=require('node:child_process');
const path=require('node:path');
const exe=path.join(__dirname,'bin','AsciiWallpaperRust.exe');
const run=(args)=>execFileSync(exe,args,{maxBuffer:10_000_000,timeout:120000,windowsHide:true});
process.stdout.write(run(['--self-test']));
process.stdout.write(run(['--cache-test']));
if(process.argv[2]) {
  const old=path.resolve(process.argv[2],'AsciiExport.exe');
  let comparisons=0;
  for(const id of ['horizon','bloom']) for(const time of [0,1,3.25,9,15]) for(const format of ['bgra','text']) {
    const rust=run(['--export','--scene',id,'--start',String(time),'--format',format]);
    const c=execFileSync(old,[...(id==='bloom'?['--bloom']:[]),'30',String(time),'1',...(format==='text'?['text']:[])],{maxBuffer:10_000_000,timeout:10000,windowsHide:true});
    if(!rust.equals(c))throw Error('C preservation mismatch '+id+' '+time+' '+format);
    comparisons++;
  }
  console.log('PASS '+comparisons+' exact exports against the original C build');
}
