import {readFileSync} from "node:fs"
const file=readFileSync(process.env.S+"/suite.wasm")
const {instance:{exports:e}}=await WebAssembly.instantiate(file)
const ptr=e.memory.buffer.byteLength
e.memory.grow(1)
const result=new Uint8Array(e.memory.buffer,ptr)
const tests=Object.keys(e).filter(k=>k.startsWith("laser_test_ga_"))
if (!tests.length) throw Error("no tests")
for(const name of tests){
  result[0]=0
  const status=e[name](ptr)
  if(status || result[0]!==1) throw Error(name+" status "+status+" value "+result[0])
}
console.log("wasm32",tests.length,"passed")
const rust=readFileSync(process.env.CARGO_TARGET_DIR+"/wasm32-unknown-unknown/release/examples/asset_refusals_wasm.wasm")
const {instance:{exports:oracle}}=await WebAssembly.instantiate(rust)
for(const name of ["verdicts","model_verdicts","motion_counts"]){
  const status=e["laser_ga_example_"+name](ptr)
  const bytes=new DataView(e.memory.buffer,ptr)
  const actual=name==="motion_counts"?bytes.getUint32(0,true):bytes.getBigInt64(0,true)
  const expected=oracle[name]()
  if(status || actual!==expected) throw Error(name+" "+status+" "+actual+" != "+expected)
  console.log(name,actual.toString(),"matches Rust")
}
const again = e.laser_ga_example_verdicts(ptr)
if(again || new DataView(e.memory.buffer,ptr).getBigInt64(0,true)!==oracle.verdicts())
    throw Error("fixture memory changed after motion checks")
