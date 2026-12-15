const fs = require("fs")
const vm = require("vm")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const addr = api.memory.grow(1) * 65536
const bytes = new Uint8Array(api.memory.buffer)
let count = 0
function replay() {
    for (const [key, f] of Object.entries(api)) {
        if (!key.startsWith("laser_test_ast_")) continue
        bytes[addr] = 0
        if (f(addr) !== 0 || bytes[addr] !== 1) throw Error(key)
        count++
    }
}
vm.runInNewContext("replay()", {replay}, {timeout: 2000})
if (!count || count !== Number(process.argv[3])) throw Error("wrong count " + count)
console.log(count, "Wasm tests passed")
