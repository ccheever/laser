const mod = new WebAssembly.Module(require('fs').readFileSync('tests.wasm'))
const e = new WebAssembly.Instance(mod).exports
if (e.laser_test_vectors(16) || new Uint8Array(e.memory.buffer)[16] !== 1)
    throw Error('vector replay failed')
