// Wasm32 uses indirect (pointer, length) slice arguments.
const fs = require("fs"), assert = require("assert");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const e = new WebAssembly.Instance(mod, {}).exports;
e.memory.grow(16);
const p = Number(e.__heap_base.value);
let bytes = new Uint8Array(e.memory.buffer);
let u = new Uint32Array(e.memory.buffer, p);
const data = p + 128, raw = p + 65536, heap = p + 256*1024;
let a = new Uint32Array(e.memory.buffer,heap);
function check(offset,expected) {
  const want=Buffer.from(expected,"hex");
  assert.equal(a[offset],want.length);
  for(let i=0;i<want.length;i++) assert.equal(a[offset+1+i],want[i]);
}
let calls=0;
const lines=fs.readFileSync(process.argv[3],"utf8").split("\n");
for (const line of lines) {
  if(!line) continue;
  const [kind,parameter,input,code,result,fix]=line.split(" ");
  if (kind==="plan"){
    const plan=Buffer.from(parameter,"hex");
    assert(data+plan.length<=raw);
    bytes.set(plan,data);
    u.set([data,plan.length/4,raw,0,raw,0,heap,a.length]);
    continue;
  }
  const s=Buffer.from(input,"hex");
  assert(raw+s.length<=heap);
  u[3]=s.length;
  bytes.set(s,raw);
  for(;;){
    assert.equal(e.laser_cr_canonical(p,p+8,+parameter,p+16,p+24,p+32),0);
    if(!a[1]) break;
    e.memory.grow(Math.ceil(a.byteLength/65536));
    bytes=new Uint8Array(e.memory.buffer);
    u=new Uint32Array(e.memory.buffer,p);
    a=new Uint32Array(e.memory.buffer,heap);
    u[7]=a.length;
  }
  assert.equal(a[2],+code);
  check(+code?a[3]:u[8],result);
  if(+code)check(a[4],fix);
  calls++;
}
console.log(calls);
