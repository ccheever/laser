import fs from 'node:fs'
const {instance: {exports: k}} = await WebAssembly.instantiate(fs.readFileSync(process.argv[3] ?? process.env.D+'/replay.wasm'))
const at=k.memory.grow(1)*65536
const output=new Uint8Array(k.memory.buffer,at,1)
let n=0
for(const [name,fn] of Object.entries(k)){
    if(!name.startsWith('laser_test_svg_')) continue
    output[0]=0
    const status=fn(at)
    if(status!==0 || output[0]!==1) throw Error('FAIL '+name.slice('laser_'.length)+' status '+status+' value '+output[0])
    n++
}
if(n!==Number(process.argv[2])) throw Error('unexpected test count '+n)
console.log(n+' Wasm32 tests passed')
