const e=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync(process.argv[2]))).exports
const p=e.memory.grow(1)*65536
let n=0
for(const [name,f] of Object.entries(e))if(name.startsWith("laser_test_")){
  const b=new Uint8Array(e.memory.buffer)
  b[p]=0
  if(f(p)!==0||b[p]!==1)throw Error(name)
  n++
}
if(!n)throw Error("missing tests")
console.log(n,"Wasm tests")
