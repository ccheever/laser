const fs = require('node:fs')
const [path, name, source, expected] = process.argv.slice(2)
const instance = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path)))
const wasm = instance.exports
const addr = 1024

function check(test, type) {
  const fn = wasm['laser_' + test] || wasm[test]
  if (!fn) throw Error('missing wasm export ' + test)
  new DataView(wasm.memory.buffer).setUint32(addr, 0xeeeeeeee, true)
  const status = fn(addr)
  // Arena growth can replace the memory buffer during the call.
  const data = new DataView(wasm.memory.buffer)
  const value = type === 'bool' ? data.getUint8(addr) : data.getUint32(addr, true)
  if (status !== 0 || value !== (type === 'bool' ? 1 : 0)) {
    throw Error(test + ' wasm status ' + status + ', result ' + value)
  }
}

if (name === '--suite') {
  const text = fs.readFileSync(source, 'utf8')
  const tests = [...text.matchAll(/^pub fn (test_\w+)\(\) -> (bool|u32):/gm)]
  if (!tests.length || tests.length !== Number(expected) ||
      new Set(tests.map(t => t[1])).size !== tests.length) {
    throw Error('incomplete wasm replay suite')
  }
  for (const [, test, type] of tests) check(test, type)
  console.log('wasm replay ' + tests.length + '/' + expected + ' passed')
} else {
  check(name, 'bool')
}
