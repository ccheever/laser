const fs=require("node:fs")
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const tests=Object.keys(api).filter(n=>n.startsWith("laser_test_origin_"))
if (!tests.length || tests.length!==Number(process.argv[3])) throw Error("wrong test count "+tests.length)
const slot=api.memory.grow(1)*65536
for(const test of tests) {
    new Uint8Array(api.memory.buffer)[slot]=0
    const status=api[test](slot)
    if (status || new Uint8Array(api.memory.buffer)[slot]!==1) throw Error(test)
}
console.log(tests.length,"Wasm cases passed")
