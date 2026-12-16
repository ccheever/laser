const bytes = require('fs').readFileSync('tests.wasm')
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = process.argv.slice(2)
if (!tests.length) throw Error('missing Wasm tests')
for (const name of tests) {
  const dst = 1024
  const result = new Uint8Array(api.memory.buffer)
  const old = result[dst]
  if (api['laser_' + name](dst) !== 0 || result[dst] !== 1) throw Error(name)
  result[dst] = old
}
console.log('replayed', tests.length)
