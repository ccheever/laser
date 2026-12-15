import {readFileSync} from 'node:fs'
const {instance:{exports:wasm}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const ptr = wasm.memory.grow(1)*65536
const tests = Object.keys(wasm).filter(name=>name.startsWith('laser_test_pt_'))
if(!tests.length) throw Error('missing exports')
for(const test of tests) {
    const flag = new Uint8Array(wasm.memory.buffer,ptr,1)
    flag[0] = 0
    if(wasm[test](ptr) || flag[0] !== 1) throw Error(test)
}
console.log(tests.length, 'wasm tests passed')
