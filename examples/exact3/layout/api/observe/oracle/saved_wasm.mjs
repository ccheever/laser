// Drive the public Wasm exports across calls with persistent host loans.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const {instance}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const {memory,__heap_base,laser_la_obs_saved_read:read,laser_la_obs_saved_change:edit,laser_la_saved_view:view,laser_la_obs_put:put}=instance.exports
const base=__heap_base.value
memory.grow(4)
const args=()=>new Uint32Array(memory.buffer,base,16)
let head=base+64
function loan(i,n) {
  args()[i*2]=head
  args()[i*2+1]=n
  head+=n*8
  return base+i*8
}
function values(i){return [...new BigUint64Array(memory.buffer,args()[2*i],args()[2*i+1])]}
const index=loan(0,8*18),img=loan(1,2+7*18),reply=loan(2,5),overlays=loan(3,32),keys=loan(4,4),out=base+48
const max=0xffffffffffffffffn
let calls=0
function test(f,inputs,want) {
  args()[12]=0xff
  if (f===edit) inputs.push(reply)
  assert.equal(f(...inputs,out),0)
  assert.equal(args()[12],want)
  calls++
}
for(let i=0;i<18;i++)test(edit,[index,img,1,max-BigInt(i),BigInt(i),max],1)
test(edit,[index,img,2,max,1n<<32n,max],1)
test(edit,[index,img,4,max,0n,0n],1)
test(read,[index,img,max,reply],1)
assert.deepEqual(values(2),[0n,max,1n<<32n,max,1n])
for(const k of [max,0n,1n<<32n,9n])test(put,[overlays,k,1n],1)
test(view,[overlays,keys],1)
assert.deepEqual(values(4),[0n,9n,1n<<32n,max])
test(edit,[index,img,3,max,0n,0n],2)
assert.deepEqual(values(2),[0n,max,1n<<32n,max,1n])
test(edit,[index,img,1,0n,1n,1n],1)
test(read,[index,img,max,reply],0)
test(read,[index,img,0n,reply],1)
assert.deepEqual(values(2),[1n,1n,max,0n,0n])
for(let i=0;i<18;i++)test(edit,[index,img,5,0n,0n,0n],2)
test(edit,[index,img,5,0n,0n,0n],0)
console.log(calls,'saved-run ABI calls passed')
