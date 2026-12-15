import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const {instance} = await WebAssembly.instantiate(readFileSync("emit.wasm"));
const k = instance.exports;
// Reserve a caller frame below the current stack top. Arena allocations
// may grow memory, so reacquire the output view after each call.
const frame = k.__stack_pointer.value - 16384;
k.__stack_pointer.value = frame;
const src = frame + 32, dst = src + 4096, ret = frame + 16;
let count = 0;
function compare(key, input, answer) {
    const fn = k["laser_cli_" + key];
    const raw = Buffer.from(input, 'hex');
    const expected = Buffer.from(answer, 'hex');
    const words = key === 'kept' || key.endsWith('_run');
    const cap = key.endsWith('_run') ? 4 : expected.length;
    assert(raw.length <= 4096 && cap < 4096);
    new Uint8Array(k.memory.buffer, src, raw.length).set(raw);
    const view = new DataView(k.memory.buffer);
    [src, raw.length, dst, cap].forEach((v, i) => view.setUint32(frame+i*4,v,true));
    const status = key === 'marks' ? k.laser_cli_forma_marks_only(...raw, ret) : fn(frame, frame+8, ret);
    assert.equal(status, 0, key);
    const after = new DataView(k.memory.buffer);
    if (key === 'marks') {
        assert.equal(Boolean(after.getUint8(ret)), expected.toString()==='true');
    } else if (words) {
        const parsing = key.endsWith('_run');
        if (parsing) assert.equal(after.getUint32(ret,true),expected[0]);
        else assert.equal(Number(after.getBigInt64(ret,true)),cap);
        expected.subarray(Number(parsing)).forEach((v,i) =>
            assert.equal(after.getUint32(dst+4*i,true),v===255 ? 0xffffffff : v));
    } else {
        assert.equal(Number(after.getBigInt64(ret,true)),expected.length,key);
        assert.deepEqual(Buffer.from(k.memory.buffer,dst,cap),expected,key);
    }
    count++;
}
for (const group of ['names','generate','export','import','css','arguments']) {
    const lines = readFileSync(new URL(group+'.txt',import.meta.url),'utf8').split('\n');
    for (const line of lines.filter(Boolean)) {
        const [a,b,c] = line.split(' ');
        if (group==='names') {
            compare('camel',a,b);
            compare('screaming',a,c);
        } else compare(a,b,c);
    }
}
console.log(count+' wasm comparisons');
