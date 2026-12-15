import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const at=Number(k.__heap_base.value);
k.memory.grow(1);
const mem=new DataView(k.memory.buffer);
for(const line of readFileSync('oracle/range.tsv','utf8').trim().split('\n')){
    const [lo,hi,step,value,want]=line.split('\t').map(BigInt);
    assert.equal(k.laser_ce_sanitize_range_value(lo,hi,step,value,at),0);
    assert.equal(mem.getBigUint64(at,true),want);
}
