import fs from 'node:fs'
const {D, R} = process.env
const {instance: {exports: k}} = await WebAssembly.instantiate(fs.readFileSync(D+'/schema.wasm'))
const input = fs.readFileSync(R+'/kernel/tables/schema.json')
const base = k.memory.grow(12)*65536
const mem = new Uint8Array(k.memory.buffer)
const words = new Uint32Array(k.memory.buffer, base, 5)
mem.set(input, base+32)
const out = base+32+input.length
function generate(len, cap) {
    words.set([base+32,len,out,cap,0])
    const status = k.laser_svg_generate(base,base+8,base+16)
    if (status) throw Error('schema trap '+status)
    return words[4]
}
if (generate(123, 65536)!==0xffffffff || generate(input.length, 20)!==0xffffffff) throw Error('bad refusal')
const size = generate(input.length,mem.length-out)
if(size===0xffffffff) throw Error('schema rejected')
fs.writeFileSync(D+'/generated.lsrk',mem.slice(out,out+size))
console.log('schema', size, 'bytes')
