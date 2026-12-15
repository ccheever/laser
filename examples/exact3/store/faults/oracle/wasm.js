const mod = new WebAssembly.Module(require('node:fs').readFileSync(process.argv[2]));
const exportsK = new WebAssembly.Instance(mod).exports;
const tests = Object.keys(exportsK).filter(n => n.startsWith("laser_test_"));
if (!tests.length || tests.length * 2 !== Number(process.argv[3])) throw Error('exports');
const mem = new Uint8Array(exportsK.memory.buffer);
for (const test of tests) {
    mem[16] = 0;
    if (exportsK[test](16) || mem[16] !== 1) throw Error(test);
}
console.log(tests.length, 'wasm vectors passed');
