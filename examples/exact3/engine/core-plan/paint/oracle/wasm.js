const fs = require('node:fs')
const [path, ...tests] = process.argv.slice(2)
const {exports: wasm} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path)))
const result = wasm.memory.buffer.byteLength - 8
for (const name of tests) {
    const run = wasm['laser_' + name] || wasm[name]
    if (run(result) !== 0 || new Uint8Array(wasm.memory.buffer)[result] !== 1)
        throw Error(name)
}
console.log(tests.length + ' wasm tests passed')
