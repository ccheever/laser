import {readFileSync} from "node:fs";
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync("follow.wasm"));
const slot=k.memory.grow(1)*65536;
for (const id of process.argv.slice(2)) {
    const names=Object.keys(k).filter(n=>n.startsWith("laser_test_cli_fs_"+id+"_"));
    if(names.length!==4) throw Error("test inventory "+id);
    let refusal=null;
    for(const name of names){
        const status=k[name](slot);
        if(status || new Uint8Array(k.memory.buffer)[slot]!==1) {
            refusal={name,status};
            break;
        }
    }
    console.log(JSON.stringify({id,refusal}));
}
