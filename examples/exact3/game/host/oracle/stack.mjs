import {readFileSync} from "node:fs"
const {instance:{exports:e}} = await WebAssembly.instantiate(readFileSync("stack.wasm"))
const q = e.memory.grow(3)*65536
const post = q + 66916
const answer = post + 65536
const bytes = new Uint8Array(e.memory.buffer)
for (let i=0; i<65535; i++) bytes[post+i]=65+i%26
const args = new Uint32Array(e.memory.buffer, answer+4, 4)
args.set([q,66916,post,65535])
const status=e.laser_gh_stack(args.byteOffset,args.byteOffset+8,answer)
if (status || bytes[answer]!==1) throw Error("queue compaction status "+status+" result "+bytes[answer])
console.log("Default Wasm stack compaction passed")
