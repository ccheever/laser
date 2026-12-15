const bytes = require("node:fs").readFileSync("suite.wasm")
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(bytes), {})
const names = Object.keys(k).filter(name => name.startsWith("laser_test_kh_"))
if (names.length !== Number(process.argv[2])) throw Error(names.length)
for (const name of names) {
  const pos = k.memory.buffer.byteLength - 8
  const data = new Uint8Array(k.memory.buffer)
  data[pos] = 0
  if (k[name](pos) || data[pos] !== 1) throw Error(name)
}
console.log(names.length)
