import {readFileSync} from "node:fs"
const {instance:{exports:e}} = await WebAssembly.instantiate(readFileSync("host.wasm"))
let n=0
const address=e.memory.grow(1)*65536
const output=new Uint8Array(e.memory.buffer)
for (const name in e) {
    if (!name.startsWith("laser_test_gh_")) continue
    output[address]=0
    const status=e[name](address)
    if (status || output[address]!==1) throw Error(name+" status "+status)
    n++
}
if (!n || n*2!==Number(process.argv[2])) throw Error("missing exports")
console.log(n+" Wasm tests passed")
