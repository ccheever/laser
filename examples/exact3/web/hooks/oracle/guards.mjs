import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const out=Number(k.__heap_base.value);
k.memory.grow(1);
const view=new DataView(k.memory.buffer);
let comparisons=0;
for (const row of readFileSync(process.argv[3],'utf8').trim().split('\n')) {
    const [mask,...answers]=row.split(' ');
    for (const [i,key] of ['early','restores','dispatch'].entries()) {
        view.setUint32(out,0,true);
        assert.equal(k['laser_web_hooks_'+key](BigInt(mask),out),0,key);
        assert.equal(view.getUint32(out,true),Number(answers[i]),key+' '+mask);
        comparisons++;
    }
}
console.log(JSON.stringify({comparisons}));
