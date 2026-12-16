import { readFileSync } from "node:fs";
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync("replay.wasm"));
const slot=k.memory.grow(1)*65536;
const names=Object.keys(k).filter(n=>n.startsWith("laser_test_cli_fs_"));
if (!names.length || names.length!==Number(process.argv[2])) throw Error("missing tests "+names.length);
for (const name of names) {
    const status=k[name](slot);
    if (status || new Uint8Array(k.memory.buffer)[slot]!==1) throw Error(name+" status="+status);
}
console.log("wasm32 passed "+names.length);
