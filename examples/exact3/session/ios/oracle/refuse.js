const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const p = w.memory.grow(1) * 65536
const misses = []
for (let i=0;i<Number(process.argv[3]);i++) {
  const name = "laser_test_ios_seed_"+i
  const test = w[name]
  if (!test) throw Error(name)
  const result = new Uint8Array(w.memory.buffer)
  result[p] = 0
  if (!test(p) && result[p] === 1) misses.push(i)
}
if (misses.length) throw Error("survived "+misses.join(","))
console.log("refused",process.argv[3])
