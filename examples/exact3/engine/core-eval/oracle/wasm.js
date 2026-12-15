const fs = require("node:fs")
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = m.memory.grow(1)*65536
for (const name of Object.keys(m).filter(x=>x.startsWith("laser_test_ce_"))) {
  const status=m[name](ptr)
  if (status || !new Uint8Array(m.memory.buffer)[ptr]) throw Error(name+" "+status)
  console.log(name)
}
