// A Wasm host can lend record rows without constructing a local array of
// an imported type. The JS Map is an independent oracle for route lookup.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const {exports:k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("tests.wasm")));
const table = k.memory.grow(1)*65536, header=table+24, span=table+40;
const out=table+48, rows=table+56, capacity=80;
const buffer=new Uint8Array(k.memory.buffer,table,56+capacity*16);
const mem=new DataView(k.memory.buffer), routes=new Map(), absent=1n<<32n;
const read=p=>mem.getBigUint64(p,true);
const count=n=>mem.setUint32(span+4,n,true);
mem.setUint32(span,rows,true);
count(capacity);
assert.equal(k.laser_rc_slots_new(42n,table),0);
const bind=id=>k.laser_rc_slot_bind(table,span,header,id,out);
const find=id=>k.laser_rc_slot_find(table,span,id,out);
function stale(id){
    const prev=buffer.slice(0,48);
    assert.equal(bind(id),0);
    assert.equal(read(out),absent+1n);
    assert.deepEqual(buffer.slice(0,48),prev);
}
function check(){
    assert.equal(mem.getUint32(table+16,true),routes.size);
    const keys=Array.from(routes.keys()).sort((a,b)=>a<b?-1:1);
    for (const [index,id] of keys.entries()){
        const at=rows+16*index;
        assert.equal(read(at),id);
        assert.equal(mem.getUint32(at+8,true),Number(routes.get(id)));
        assert.equal(mem.getUint32(at+12,true),0);
        assert.equal(find(id),0);
        assert.equal(read(out),routes.get(id));
    }
    for (let i=0n;i<100n;i++){
        assert.equal(find(i),0);
        assert.equal(read(out),routes.get(i)??absent);
    }
}
count(0);
check();
count(capacity);
for(let i=0;i<64;i++){
    const id=i===0?0xffffffffffffffffn:BigInt((i*53)%67);
    assert.equal(k.laser_rc_registration_new(43n,i,header),0);
    stale(id);
    assert.equal(k.laser_rc_registration_new(42n,i,header),0);
    assert.equal(bind(id),0);
    assert.equal(read(out),absent);
    routes.set(id,BigInt(i));
    assert.equal(bind(id),0);
    assert.equal(read(out),BigInt(i));
    assert.equal(bind(0xffffffffffffffffn),0);
    assert.equal(read(out),0n);
    assert.equal(k.laser_rc_slot_commit(table,header,out),0);
    assert.equal(mem.getUint8(out),1);
    assert.equal(read(table+8),BigInt(i+1));
    assert.equal(mem.getUint32(table+20,true),0);
    stale(id);
    check();
}
count(routes.size);
assert.equal(find(0n),0);
for (const [len,op] of [[64,bind],[63,bind],[63,find],[0,find]]) {
    count(len);
    const before=buffer.slice();
    assert.equal(op(13n),4);
    assert.deepEqual(buffer,before);
}
