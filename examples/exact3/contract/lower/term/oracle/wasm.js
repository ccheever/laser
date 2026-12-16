const fs = require("node:fs");
// Node 26 can hang in shutdown after an uncaught assertion. Report the
// failure and leave without running exit handlers.
let current = "";
process.on("uncaughtException", e => {
    process.stderr.write(String(e && e.stack || e)+"\nwhile replaying "+current+"\n");
    process.reallyExit(1);
});
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const start = api.memory.buffer.byteLength;
api.memory.grow(160);
let raw = new Uint8Array(api.memory.buffer);
let mem = new DataView(raw.buffer);
// cl_emit_warnings allocates arenas, which can grow memory and detach
// the views. Take fresh ones after any call that may allocate.
function views() {
    if (raw.buffer !== api.memory.buffer) {
        raw = new Uint8Array(api.memory.buffer);
        mem = new DataView(raw.buffer);
    }
}
let cursor;
function slice(data, width) {
    const at = cursor;
    cursor += 8;
    mem.setUint32(at, cursor, true);
    mem.setUint32(at + 4, data.length / width, true);
    raw.set(data, cursor);
    cursor += (data.length + 7) & ~7;
    return at;
}
// The adapter retries a capacity refusal (status 2) with more scratch.
// Start each pass small and double, so every plan also refuses and
// recovers at several sizes; the published answer must not change.
const CELLS = 600000;
let grown = 0;
function check(...args) {
    for (let cells = 192; ; cells = Math.min(2*cells, CELLS)) {
        mem.setUint32(m + 4, cells, true);
        assert.equal(api.laser_cl_termination_check(m, ...args, start), 0);
        const status = mem.getUint32(start, true);
        if (status !== 2) {
            assert.equal(status, 0, current);
            return;
        }
        assert.ok(cells < CELLS, current + " still refuses at " + CELLS + " cells");
        grown++;
    }
}
// Warnings run on a published analysis. On status 2 restore that
// analysis and offer more scratch, as the adapter does.
function warn(...args) {
    let cells = mem.getUint32(m + 4, true);
    const base = mem.getUint32(m, true);
    const saved = raw.slice(base, base + 8*cells);
    for (; ; cells = Math.min(2*cells, CELLS)) {
        raw.set(saved, base);
        mem.setUint32(m + 4, cells, true);
        assert.equal(api.laser_cl_termination_check_warnings(m, ...args, start), 0);
        const status = mem.getUint32(start, true);
        if (status !== 2) {
            assert.equal(status, 0, current);
            return;
        }
        assert.ok(cells < CELLS, current + " warnings still refuse at " + CELLS + " cells");
        grown++;
    }
}
// The warning entry points run the bounds pass themselves; on status 2
// they start again with more scratch.
function entry(fn, ...args) {
    for (let cells = 192; ; cells = Math.min(2*cells, CELLS)) {
        mem.setUint32(m + 4, cells, true);
        assert.equal(fn(m, ...args, start), 0);
        const status = mem.getUint32(start, true);
        if (status !== 2) {
            assert.equal(status, 0, current);
            return;
        }
        assert.ok(cells < CELLS, current + " warnings still refuse at " + CELLS + " cells");
        grown++;
    }
}
let total = 0;
// One scratch area serves every plan. K starts each pass from its own header.
cursor = start + 8;
const m = slice(Buffer.alloc(8*CELLS), 8);
const label = slice(Buffer.alloc(64), 1);
function warningId(kind) {
    assert.equal(api.laser_cl_termination_warning_id(kind, label, start), 0);
    const n = mem.getUint32(start, true);
    assert.ok(n <= 64, current);
    return Buffer.from(raw.subarray(label + 8, label + 8 + n)).toString("utf8");
}
assert.equal(warningId(0), "lower-termination-bound");
assert.equal(warningId(1), "unbounded-render-rows");
assert.equal(api.laser_cl_termination_warning_id(2, label, start), 0);
assert.equal(mem.getUint32(start, true), 0xffffffff);
const first = cursor;
const files = process.argv.slice(4);
const lines = (files.length ? files : ["plans.txt"]).flatMap(f => fs.readFileSync(f,"utf8").trim().split("\n"));
for (const line of lines) {
    const [name,mode,...fields] = line.split(" ");
    current = name;
    const [plan,text,code,d,spans,w,checked,compiled] = fields.map(hex => Buffer.from(hex,"hex"));
    cursor = first;
    const b = slice(Buffer.alloc(2*w.length+(compiled?compiled.length:0)+1024), 1);
    const p = slice(plan,4), t = slice(text,1), c = slice(code,1), s = slice(spans,4);
    const cell = i => mem.getBigUint64(m+8+i*8,true);
    const u = i => Number(cell(i));
    // Pass::run does not request iteration-site tracking.
    check(p,t,c,0,0);
    assert.equal(u(38),0,name);
    check(p,t,c,Number(mode),0);
    if(name==="target") assert.equal(u(44),0,"both jumps use one target");
    let off=0;
    function word(n) {
        assert.equal(BigInt(n),d.readBigUInt64LE(off),name+" at "+off);
        off+=8;
    }
    word(u(38)); word(u(50)); word(u(33));
    total += u(33);
    for(let i=0;i<14;i++){word(u(64+i));word(u(80+i));}
    for(let at=u(31);at;at=u(at)){
        word(u(at+1));word(u(at+2));word(u(at+3));
        for(let j=4;j<6;j++){
            const q=u(at+j), root=u(q+6);
            if(!root){word(0);word(cell(q+5));}
            else if(!u(root)){word(1);word(cell(root+2));}
            else{
                word(2);word(u(root+5));
                for(let i=0;i<u(root+5);i++)word(cell(u(root+4)+i));
            }
        }
    }
    assert.equal(off,d.length);
    function rows(pos, map=spans, w0=w) {
        const w=w0, spans=map;
        assert.equal(u(55),w.readUInt32LE(pos),name);
        pos+=4;
        for(let at=u(53);at;at=u(at)){
            const span=u(at+3);
            for(let i=0;i<4;i++){
                assert.equal(span?spans.readUInt32LE((span+i)*4):0,w.readUInt32LE(pos));
                pos+=4;
            }
            const id=warningId(u(at+2));
            const range=cell(at+4), begin=b+8+Number(range>>32n), len=Number(range&0xffffffffn);
            assert.equal(id.length,w.readUInt32LE(pos));
            assert.equal(len,w.readUInt32LE(pos+4));
            pos+=8;
            assert.equal(id,w.toString("utf8",pos,pos+id.length));pos+=id.length;
            assert.equal(Buffer.compare(raw.subarray(begin,begin+len),w.subarray(pos,pos+len)),0,name);
            pos+=len;
        }
        return pos;
    }
    // The adapter's delivery: the shared cl_emit_warnings over one row
    // per span (root first) must repeat the list it reads, in order.
    function emitted(map) {
        const n=u(55), coords=[[map.readUInt32LE(4),map.readUInt32LE(8),map.readUInt32LE(12),map.readUInt32LE(16)]];
        for(let at=164;at<map.length;at+=16) coords.push([0,4,8,12].map(k=>map.readUInt32LE(at+k)));
        const r=Buffer.alloc(24*coords.length);
        coords.forEach((c,k)=>[k,...c,0].forEach((x,j)=>r.writeUInt32LE(x,24*k+4*j)));
        const rs=slice(r,4), ss=slice(Buffer.alloc(4+16*n),4), ws=slice(Buffer.alloc(36*n),4), ts=slice(Buffer.alloc(mem.getUint32(b+4,true)+64*n),1);
        assert.equal(api.laser_cl_termination_emit(m,b,rs,ss,ws,ts,start),0);
        views();
        assert.equal(mem.getUint32(start,true),0,name+" emit");
        const at32=(s,i)=>mem.getUint32(mem.getUint32(s,true)+4*i,true);
        assert.equal(at32(ss,0),n,name);
        let i=0;
        for(let at=u(53);at;at=u(at),i++){
            const site=u(at+1), tag=u(site+1);
            assert.deepEqual([0,1,2].map(k=>at32(ss,1+4*i+k)),[tag,u(site+2),tag===3?u(site+3):0],name);
            const off=u(at+3), h=off<=1?0:1+(off-41)/4;
            assert.equal(at32(ss,4+4*i),h,name);
            assert.deepEqual([4,5,6,7].map(k=>at32(ws,9*i+k)),coords[h],name);
            const tb=mem.getUint32(ts,true), txt=k=>Buffer.from(raw.subarray(tb+at32(ws,9*i+2*k),tb+at32(ws,9*i+2*k+1)));
            assert.equal(txt(0).toString("utf8"),warningId(u(at+2)),name);
            const range=cell(at+4), begin=b+8+Number(range>>32n);
            assert.equal(Buffer.compare(txt(1),raw.subarray(begin,begin+Number(range&0xffffffffn))),0,name);
        }
        assert.equal(i,n,name);
    }
    // Rust's first list is plan_warnings_mapped with a source map, else
    // plan_warnings; append_warnings on an admitted plan gives the same.
    const mapped = spans.length!==0;
    if (mapped) entry(api.laser_cl_termination_plan_warnings_mapped,b,p,t,c,s);
    else entry(api.laser_cl_termination_plan_warnings,b,p,t,c);
    let pos=rows(0);
    // Clear the published list first, so an append that does no work
    // cannot pass on the rows of the call before it.
    const clear = () => { for (const i of [53,54,55]) mem.setBigUint64(m+8+i*8,0n,true); };
    if (mapped) {
        clear();
        entry(api.laser_cl_termination_append_warnings,b,p,t,c,s,1);
        assert.equal(rows(0),pos);
    }
    // A compiled contract: the compiler's own termination warnings,
    // mapped through the checked root's spans as well.
    if (compiled) {
        const cs = slice(checked,4);
        clear();
        entry(api.laser_cl_termination_append_warnings,b,p,t,c,cs,1);
        assert.equal(rows(0,checked,compiled),compiled.length,name+" compiled warnings");
        emitted(checked);
    }
    // The second list is Check::warnings, with render rows when mapped.
    check(p,t,c,Number(mode),0);
    warn(b,p,t,s,Number(mapped),0);
    pos=rows(pos);
    assert.equal(pos,w.length);
}
// A refused lowering appends nothing and reads no buffer.
cursor = first;
const none = [8, 1, 4, 1, 1, 4].map(w => slice(Buffer.alloc(0), w));
assert.equal(api.laser_cl_termination_append_warnings(...none, 0, start), 0);
assert.equal(mem.getUint32(start, true), 0);
console.log(total,"Wasm sites,",grown,"capacity refusals retried");
if (process.argv[3]) {
    for(const line of fs.readFileSync(process.argv[3],"utf8").trim().split("\n")){
        const [tag,n,yes]=line.split(" ");
        assert.equal(api.laser_cl_termination_site_bound_holds_for_all_admitted_values(Number(tag),BigInt(n),start),0);
        assert.equal(raw[start],Number(yes==="true"));
    }
}
