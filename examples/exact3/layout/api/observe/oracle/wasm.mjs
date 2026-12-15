import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const [file, n] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(file))
const {memory,__heap_base,laser_la_obs_replay}=instance.exports
const p=__heap_base.value
memory.grow(1)
const ok=new Uint8Array(memory.buffer,p,1)
for(let i=0;i<Number(n);i++){
  ok[0]=0
  assert.equal(laser_la_obs_replay(i,p),0,'trap '+i)
  assert.equal(ok[0],1,'mismatch '+i)
}
console.log(n,'Wasm tests passed')
