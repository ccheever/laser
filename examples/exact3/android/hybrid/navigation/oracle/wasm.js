const fs = require("node:fs");
const assert = require("node:assert/strict");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(mod), []);
const k = new WebAssembly.Instance(mod).exports;
const base = k.memory.grow(2) * 65536;
const mem = Buffer.from(k.memory.buffer);
const slot = base + 120;
const offset = i => base + 512 + 4096 * i;
function loan(i, bytes, width = 1) {
    const ptr = base + i * 8;
    const capacity = typeof bytes === "number" ? bytes*width : bytes.length;
    assert.ok(capacity < 4096 && capacity % width === 0);
    mem.writeUInt32LE(offset(i),ptr);
    mem.writeUInt32LE(capacity / width,ptr+4);
    mem.fill(90,offset(i),offset(i)+4096);
    if (Buffer.isBuffer(bytes)) bytes.copy(mem,offset(i));
    return ptr;
}
function call(name, ...args) {
    assert.equal(k["laser_ah_entries_delta_"+name](...args, slot),0);
}
function equal(i, bytes) {
    assert.deepEqual(mem.subarray(offset(i),offset(i)+bytes.length),bytes);
    assert.equal(mem[offset(i)+bytes.length],90);
}
let count = 0;
for (const line of fs.readFileSync(process.argv[3],"utf8").trim().split("\n")) {
    const [op, bits, first, end, top, ...args] = line.split(" ");
    const f=Number(bits);
    const [rows,pops,cols,data,out] = args.map(s => Buffer.from(s==="-"?"":s,"hex"));
    const n=rows.length/40;
    const input=loan(0,rows,8);
    if (op==="1") {
        call("predictive_back_enabled",input);
        assert.equal(mem[slot],f&1);
        if(n) {
            call("is_placeholder",rows.readBigUInt64LE());
            assert.equal(mem[slot],(f>>1)&1);
        }
        call("encode_entries_tail",input,loan(1,data.length));
        assert.equal(mem.readBigInt64LE(slot),BigInt(data.length));
        equal(1,data);
    } else if (op==="2") {
        call("decode_entries_tail",loan(1,data),loan(2,out.length/8,8));
        assert.equal(mem.readInt32LE(slot),f?out.length/40:-2);
        equal(2,out);
    } else if (op==="3") {
        call("mark_back_incoming",input,loan(1,pops,8),loan(2,cols,4),Number(!(f&128)),f&1,
            loan(3,5*n,8),loan(4,n,4),loan(5,n,4),loan(6,n,8),loan(7,n,4));
        assert.equal(mem.readInt32LE(slot),0);
        equal(0,out);
    } else if (op==="4") {
        call("extract_entries_with",input,loan(1,cols,4),Number(!(f&128)),f&1,Number(first),Number(end),
            (f>>1)&1,BigInt(top),loan(2,n,4),loan(3,n*5,8));
        assert.equal(mem.readInt32LE(slot),n);
        equal(3,out);
    } else {
        assert.equal(op,"5");
        call("columns_disjoint_for_occlusion",input,loan(1,out,8));
        assert.equal(mem[slot],f&1);
    }
    count++;
}
console.log(count);
