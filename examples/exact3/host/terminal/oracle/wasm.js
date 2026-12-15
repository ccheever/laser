const fs = require("node:fs")
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const tests = Object.keys(k).filter(name=>name.startsWith("laser_test_"))
for(const name of tests) {
  if(k[name](32) || !new Uint8Array(k.memory.buffer)[32]) throw Error(name)
}
if(!tests.length) throw Error("missing exports")
console.log(tests.length)
