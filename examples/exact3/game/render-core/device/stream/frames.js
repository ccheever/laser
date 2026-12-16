// Replay the same registrations through the Wasm ABI. Rust emits all
// expected packets, including little-endian lengths and both checksums.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("module.wasm"))).exports;
const base = api.memory.grow(20) * 65536;
const bytes = Buffer.from(api.memory.buffer);
let frames = 0, size = 0, commands = 0;
for (const line of fs.readFileSync("cases","utf8").trim().split("\n")) {
    const [id, len, commandBytes, dataBytes] = line.split(" ");
    const [n, width, mode, live] = id.split("-").map(Number);
    let pos = base;
    const alloc = count => {
        const at = pos;
        pos += Math.ceil(count/16)*16;
        assert(pos <= bytes.length);
        bytes.fill(0,at,pos);
        return at;
    };
    const slice = (count,stride=1) => {
        const desc = alloc(8);
        bytes.writeUInt32LE(alloc(count*stride),desc);
        bytes.writeUInt32LE(count,desc+4);
        return desc;
    };
    const handles = alloc(16), stream = alloc(32), shader = alloc(12), result = alloc(8);
    const rows = slice(n + Math.floor(n/3) + 1,16);
    const cmds = slice(+commandBytes), data = slice(+dataBytes), out = slice(+len);
    const text = slice(width+4), key = slice(32);
    bytes.writeUInt32LE(91,handles);
    bytes.writeUInt32LE(17,handles+4);
    for (let i=0; i<n; ++i) {
        const force = mode===2 && i%3===2;
        const present = mode!==0 && !(mode===2 && i%3===0);
        bytes.writeUInt32LE(width+i%5,text+4);
        bytes.writeUInt32LE(present ? 32 : 0,key+4);
        for (let j=0;j<width+i%5;++j) bytes[bytes.readUInt32LE(text)+j]=65+(i+j)%26;
        for (let j=0;j<32;++j) bytes[bytes.readUInt32LE(key)+j]=(i*73+j*151)&255;
        bytes.writeUInt32LE(255,result);
        assert.equal(api.laser_rc_module_push(handles,rows,stream,cmds,data,text,key,+force,shader,result),0,id);
        assert.equal(bytes.readUInt32LE(result),0,id);
        assert.deepEqual([0,4,8].map(k=>bytes.readUInt32LE(shader+k)),[4,17+i,91]);
    }
    assert.equal(api.laser_rc_module_frame(stream,cmds,data,out,live,result),0,id);
    assert.equal(bytes.readUInt32LE(result),0,id);
    const start = bytes.readUInt32LE(out);
    const expected = fs.readFileSync("frames/"+id+".bin");
    assert(bytes.subarray(start,start+(+len)).equals(expected),id);
    assert.equal(api.laser_rc_module_decide(handles,rows,stream,1,result),0,id);
    assert.equal(bytes[result],1,id);
    assert.equal(bytes.readUInt32LE(handles+8),n);
    assert.equal(bytes.readUInt32LE(handles+12),0);
    frames++;
    size+=expected.length;
    commands+=n;
}
assert.equal(frames,120);
console.log(JSON.stringify({frames,size,commands}));
