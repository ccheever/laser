import {readFileSync} from "node:fs";
const {instance}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const api=instance.exports;
const tests=Object.keys(api).filter(k=>k.startsWith("laser_test_web_"));
if (!tests.length) throw Error("missing Wasm tests");
for(const name of tests) {
    // No K call retains a reference after return. Use an aligned scratch word.
    const ptr=api.memory.buffer.byteLength-16;
    new DataView(api.memory.buffer).setUint32(ptr,0,true);
    const status=api[name](ptr);
    if(status!==0 || !new DataView(api.memory.buffer).getUint8(ptr))
        throw Error(name+" status "+status);
}
console.log(tests.length);
