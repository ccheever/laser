import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

const word = n => [n&255,n>>>8&255,n>>>16&255,n>>>24];
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const put = (key,value) => [...word(key.length),...word(value?.length ?? -1),...key,...(value??[])];
const keys = rows => [...word(rows.length),...rows.flatMap(k=>[...word(k.length),...k])];
function worker(path, skip=0) {
  const control={bypass:i=>Number(i===skip)};
  const events=[], visits=[], files=Array.from({length:14},()=>new Uint8Array());
  let failure, stop, wasm;
  const view=(p,n)=>new Uint8Array(wasm.memory.buffer,p>>>0,n>>>0);
  function effect(name,f,a,n) {
    events.push([name,f,a,n]);
    if(failure?.[0]===name && (failure[2]===undefined || failure[2]===f)){const result=failure[1];failure=null;return result}
    return 0;
  }
  function resize(f,n){
    const b=new Uint8Array(n);
    b.set(files[f].subarray(0,n));files[f]=b;
  }
  const host={
    files:()=>12,allowance:()=>-1n,
    len:f=>BigInt(effect('len',f)||files[f].length),
    read(f,a,p,n){
      const err=effect('read',f,a,n);
      if(err)return err;
      if(Number(a)+n>files[f].length)return -2;
      view(p,n).set(files[f].subarray(Number(a),Number(a)+n));return 0;
    },
    write(f,a,p,n){
      const err=effect('write',f,a,n);
      if(err)return err;
      if(Number(a)+n>files[f].length)resize(f,Number(a)+n);
      files[f].set(view(p,n),Number(a));return 0;
    },
    truncate(f,n){const err=effect('truncate',f,n);if(!err)resize(f,Number(n));return err},
    flush:f=>effect('flush',f),
    visit(k,n,p,m){visits.push([[...view(k,n)],p?[...view(p,m)]:null]);return visits.length<stop?1:0}
  };
  wasm=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(path)),{host,control}).exports;
  const s=wasm.session_new();
  const capture=[];
  function call(name,args=[],data,limit=Infinity) {
    if(data){
      const p=wasm.input(s,data.length);
      assert(p);view(p,data.length).set(data);
    }
    stop=limit;
    const result=wasm[name](s,...args);
    const d=[...new BigUint64Array(wasm.memory.buffer,wasm.details(s),3)];
    if(result===7||result===10){
      d[0]=new TextDecoder().decode(view(Number(d[0]),Number(d[1])));
    }else if(name==='get_many'&&!result){
      const words=new DataView(wasm.memory.buffer,Number(d[0]),Number(d[1])*8);
      d[0]=Array.from({length:Number(d[1])},(_,i)=>{
        const ptr=words.getUint32(i*8,true),n=words.getUint32(i*8+4,true);
        return n===0xffffffff?null:[...view(ptr,n)];
      });
    }
    capture.push([name,result,d,visits.splice(0),events.splice(0),wasm.debt(s,0),wasm.debt(s,1),files.map(digest)]);
    return result;
  }
  assert.equal(wasm.pool(),12);
  assert.equal(wasm.input(s,67108865),0);
  call('close');call('commit',[0],[0]);call('get',[],[3]);
  call('options',[32768,1n,0n,0n]);
  for(const code of [-1,-2,-3,-4]){failure=['len',code];call('open',[1n])}
  call('open',[1n]);call('served');call('open',[2n]);call('destroy');
  call('options',[32768,1n,0n,0n]);
  failure=['flush',-3,3];
  call('commit',[1],[...word(4),...put([1],[7]),...put([2],[]),...put([1],[8]),...put([4],[42])]);
  call('served');call('served');
  call('get',[],[1]);call('get',[],[3]);call('get',[],[]);
  call('get_many',[],keys([[1],[2],[3],[1]]));call('get_many',[],keys([]));
  call('range',[1],[0,0,...word(8)],1);
  call('range',[0],[1,...word(1),1,2,...word(1),4,...word(2)]);
  call('space');call('backpressure_count');
  call('commit',[0],[...word(1),...put([1],null)]);
  for(let i=0;i<5;i++){call('maintain');call('served')}
  call('close');call('open',[0n]);call('open',[2n]);call('get',[],[4]);
  call('close');call('destroy');call('served');call('open',[3n]);call('close');
  call('options',[32768,1048576n,4n,3145728n]);
  wasm.session_drop(s);
  return capture;
}
const reference=worker('original.wasm'),candidate=worker('adapted.wasm');
for (const [i,step] of reference.entries()) assert.deepEqual(candidate[i],step);
assert.equal(candidate.length,reference.length);
let refused=0;
if (process.argv[2]) {
  assert.deepEqual(worker('control.wasm'),reference);
  const survivors=[];
  for(const [name,i] of Object.entries(JSON.parse(process.argv[2]))){
    try {assert.deepEqual(worker('control.wasm',i),reference);}
    catch (e){
      if(!(e instanceof WebAssembly.RuntimeError || e instanceof assert.AssertionError || e instanceof RangeError)) throw e;
      refused++;continue;
    }
    survivors.push(name);
  }
  assert.deepEqual(survivors,[]);
}
console.log(JSON.stringify({refused,calls:candidate.length,effects:candidate.reduce((n,x)=>n+x[4].length,0)}));
