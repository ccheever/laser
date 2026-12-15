// The exact same replay functions and Rust vector files as replay.py.
// Exit 42 means a tested result disagreed. Build and harness errors are fatal.
import {readFileSync as read} from 'node:fs';
import assert from 'node:assert/strict';
const {exports:w} = new WebAssembly.Instance(new WebAssembly.Module(read(process.argv[2])));
const base=w.memory.grow(1200)*65536;
const mem=new Uint8Array(w.memory.buffer,base);
const slots=new Uint32Array(w.memory.buffer,base);
function refuse(name,status) {
    console.log(JSON.stringify({failed:name,status}));
    process.exit(42);
}
function compare(name,...args) {
    mem[16]=0;
    const status=w['laser_'+name](...args,base+16);
    if (status || mem[16]!==1) refuse(name,status);
}
const tests=Object.keys(w).filter(k=>k.startsWith('laser_test_gm_'));
const guards=tests.filter(k=>k.startsWith('laser_test_gm_guard_'));
assert.equal(tests.length-guards.length,23);
for(const name of tests.reverse()) compare(name.slice(6));
// K returns an overflow trap on the checked preconditions Rust also rejects.
for(const [name,args] of [['gm_exact_colour_channel',[0,0,257]],['gm_exact_colour_channel',[4294967295,0,0]],['gm_exact_colour_channel',[2,16,2147483647]],['gm_exact_track_past',[0,1,2,16]]]) {
    const status=w['laser_'+name](...args,base+16);
    if(status===0) refuse(name,status);
}
function check(name,data,...args) {
    mem.set(data,64);
    slots.set([base+64,data.length]);
    compare('gm_replay_'+name,base,...args);
}
check('cases',read('cases.bin'));
check('scalars',read('scalars.bin'));
for (const [name,edges,stride,seed] of [['roots',18,4,0x71932ac5],['norm',1314,36,0x1932ac57]]) {
    const bytes=read(name+'.bin');
    check(name,bytes.subarray(0,edges*stride),0,1);
    check(name,bytes.subarray(edges*stride),seed,0);
}
check('mix',read('mix.bin'),7n);
console.log(JSON.stringify({passed:tests.length,overflow:4,streams:5}));
