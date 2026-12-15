import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const {instance:{exports:api}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const result=Number(api.__heap_base.value);
api.memory.grow(1);
const view=new DataView(api.memory.buffer);
assert.equal(api.laser_test_lb_dispatch(result),0);
assert.equal(view.getUint8(result),1);
for(const edit of [0,1]){
    for(const factory of [0,1,2,3,4,5,6,7,0xffffffff]){
        view.setUint32(result,123,true);
        const status=api.laser_lb_dispatch_probe(factory,edit,result);
        assert.equal(status,factory>6 ? 4 : 0);
        assert.equal(view.getUint32(result,true),factory>6 ? 123 : Number(factory>=5));
    }
}
