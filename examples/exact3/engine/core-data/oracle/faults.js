// Keep a separate Wasm instance for each fault. A failed wrapper must
// never contaminate the baseline or a subsequent fault.
const mod = new WebAssembly.Module(require("node:fs").readFileSync(process.argv[2]))
const groups = new Map()
for (const { name } of WebAssembly.Module.exports(mod)) {
  const hit = /^laser_test_(f\d+_)(test_\w+)$/.exec(name)
  if (!hit) continue
  if (!groups.has(hit[1])) groups.set(hit[1], [])
  groups.get(hit[1]).push([name, hit[2]])
}
const results = {}
for (const [id, cases] of groups) {
  const w = new WebAssembly.Instance(mod).exports
  const p = w.memory.grow(1) * 65536
  function passes(fn) {
    new Uint8Array(w.memory.buffer)[p] = 0
    return w[fn](p) === 0 && new Uint8Array(w.memory.buffer)[p] === 1
  }
  results[id] = null
  for (const [fn, test] of cases) {
    if (!passes("laser_" + test)) throw Error("failed baseline " + test)
    if (!passes(fn)) {
      results[id] = test
      break
    }
  }
}
console.log(JSON.stringify(results))
