import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const {instance} = await WebAssembly.instantiate(readFileSync("emit.wasm"));
const k = instance.exports;
// Host and arenas each own only pages they grow themselves.
const frame = k.memory.grow(1) * 65536;
const src = frame + 128, dst = src + 16384, ret = frame + 64;
let count = 0;
function compare(key, input, answer) {
    const fn = k["laser_cli_" + key];
    const raw = Buffer.from(input, 'hex');
    const expected = Buffer.from(answer, 'hex');
    const words = key === 'kept' || key === 'fe_evict' || key.endsWith('_run');
    const cap = key.endsWith('_run') ? 4 : expected.length;
    assert(raw.length <= 16384 && cap < 8192);
    new Uint8Array(k.memory.buffer, src, raw.length).set(raw);
    const view = new DataView(k.memory.buffer);
    const args = [src, raw.length];
    if (key === "fe_cascade") {
        const n = raw.length+1;
        assert(n*28 <= 32768);
        let at = frame+32768;
        for (const len of [n,n,n,4*n]) {
            new Uint32Array(k.memory.buffer,at,len).fill(0);
            args.push(at,len);
            at += 4*len;
        }
    }
    args.push(dst,cap);
    args.forEach((v, i) => view.setUint32(frame+i*4,v,true));
    const status = key === 'marks' ? k.laser_cli_forma_marks_only(...raw, ret) : fn(...Array.from({length:args.length/2},(_,i)=>frame+i*8),ret);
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
for (const group of ['names','generate','export','import','css','plan','arguments','seams']) {
    const lines = readFileSync(new URL(group+'.txt',import.meta.url),'utf8').split('\n');
    for (const line of lines.filter(Boolean)) {
        const [a,b,c] = line.split(' ');
        if (group==='names') {
            compare('camel',a,b);
            compare('screaming',a,c);
        } else compare(a,b,c);
    }
}
// Reacquire each borrowed view because the K arenas may grow memory.
const state = src+512, dirs = state+256;
function walk(kind, id, name, text, op, path) {
    const a=Buffer.from(name), b=Buffer.from(text);
    const view=new DataView(k.memory.buffer);
    new Uint8Array(k.memory.buffer,src,256).set(a);
    new Uint8Array(k.memory.buffer,src+256,256).set(b);
    [src,a.length,src+256,b.length,state,64,dirs,4,dst,128].forEach((v,i)=>
        view.setUint32(frame+4*i,v,true));
    assert.equal(k.laser_cli_fe_walk(kind,id,frame,frame+8,frame+16,frame+24,frame+32,ret),0);
    const after=new DataView(k.memory.buffer);
    assert.equal(Number(after.getBigInt64(ret,true)),op);
    if (path!==undefined) assert.equal(after.getUint32(state+4,true),path);
    count++;
}
walk(5,0,'','',1,0);
walk(1,1,'a','',4);
walk(1,2,'b','',4);
walk(2,3,'.json','',4);
walk(3,4,'x.JsOn','',2,4);
walk(6,4,'x.JsOn','{}',4);
walk(0,-1,'','',1,2);
walk(0,-1,'','',1,1);
walk(2,5,'y.json','',2,5);
walk(6,5,'a\\y.json','é',4);
walk(0,-1,'','',0);
assert.equal(Buffer.from(k.memory.buffer,dst+28,18).toString(),'x.JsOn{}a/y.jsoné');
walk(4,0,'','',2,0);
walk(6,0,'a/b\\c','x',0);
assert.equal(Buffer.from(k.memory.buffer,dst+20,4).toString(),'b\\cx');
// Scalar offsets are u64 even on wasm32.
function parts() {
    const q=state+128;
    new BigUint64Array(k.memory.buffer,q,6).fill(0n);
    new Uint8Array(k.memory.buffer,src,2).set([98,97]);
    const view=new DataView(k.memory.buffer);
    [src,1,src+1,1,q,6].forEach((v,i)=>view.setUint32(frame+4*i,v,true));
    assert.equal(k.laser_cli_fe_part(4294967295n,4294967296n,frame,ret),0);
    assert.equal(new DataView(k.memory.buffer).getBigInt64(ret,true),4294967296n);
    count++;
    assert.equal(k.laser_cli_fe_prune(15n,frame,frame+8,ret),0);
    assert.equal(new DataView(k.memory.buffer).getUint32(ret,true),2);
    count++;
    for (const op of [3n,2n,1n,4n,0n]) {
        assert.equal(k.laser_cli_fe_order(2n,0,frame,frame+8,1,1,frame+16,ret),0);
        assert.equal(new DataView(k.memory.buffer).getBigInt64(ret,true),op);
        count++;
    }
}
parts();
console.log(count+' wasm comparisons');
