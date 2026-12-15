const fs = require("node:fs");
const [modulePath, dataPath, size, count] = process.argv.slice(2);
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(modulePath))).exports;
const data = fs.readFileSync(dataPath);
const bytes = 36 + data.length + 4 * Number(size);
const p = k.memory.grow(Math.ceil(bytes / 65536)) * 65536;
const args = new Uint32Array(k.memory.buffer, p, 5);
args.set([p+32,data.length,p+32+data.length+(4-data.length%4)%4,4*Number(size),0xffffffff]);
new Uint8Array(k.memory.buffer,p+32,data.length).set(data);
const status = k.laser_md_replay(p,p+8,p+16);
if (status || args[4]) throw Error("status "+status+" failed case "+args[4]);
console.log("replayed",count,"vectors on Wasm32");
if (process.argv[6] === "guards") {
    args[4] = 0xffffffff;
    const code = k.laser_md_guards(p+16);
    if (code || args[4]) throw Error("guard status "+code+" failed test "+args[4]);
    console.log("matched private guards");
}
