// Exercise the exact standalone Wasm program produced by oracle/loans.py.
// The public schema is the layout contract. Padding bytes are unspecified.
const fs = require("node:fs");
const path = require("node:path");
const dir = path.join(process.argv[2], "loans");
const schema = fs.readFileSync(path.join(dir, "types.lsrk"), "utf8");
const binary = fs.readFileSync(path.join(dir, "loans.wasm"));
const { exports: api } = new WebAssembly.Instance(new WebAssembly.Module(binary));
const base = api.memory.grow(1) * 65536;
const bytes = new Uint8Array(api.memory.buffer);
const view = new DataView(api.memory.buffer);
const src = base + 128, dst = base + 8192, result = base + 16;
view.setUint32(base, src, true);
view.setUint32(base + 8, dst, true);
const widths = { u8: 1, u32: 4, i32: 4, u64: 8, i64: 8 };
const align = (offset, width) => Math.ceil(offset / width) * width;
let copies = 0, fields = 0, short = 0;
for (const [, name, body] of schema.matchAll(/^pub record (\w+):\n((?:\t[^\n]+\n?)+)/gm)) {
    const copy = api["laser_rc_probe_" + copies];
    const ranges = [];
    let end = 0, alignment = 1;
    for (const spec of body.trim().split("\n")) {
        const width = widths[spec.split(":")[1].trim()];
        if (!width) throw Error(name + " has a non-integer field");
        alignment = Math.max(alignment, width);
        end = align(end, width);
        ranges.push([end, end + width]);
        end += width;
    }
    const stride = align(end, alignment);
    if (!stride || stride >= dst - src) throw Error(name + " unexpected stride");
    for (let i = 0; i < stride; ++i) bytes[src + i] = 1 + (i + copies) % 251;
    bytes.fill(0, dst - 1, dst + stride + 1);
    for (const [input, output] of [[0, 1], [1, 0], [1, 1]]) {
        view.setUint32(base + 4, input, true);
        view.setUint32(base + 12, output, true);
        bytes[result] = 0xff;
        const status = copy(base, base + 8, result);
        if (status || bytes[result] !== (input & output)) throw Error(name + " failed loan");
        if (bytes[dst - 1] || bytes[dst + stride]) throw Error(name + " exceeded destination");
        if (!input || !output) {
            if (bytes.subarray(dst, dst + stride).some(x => x !== 0)) throw Error(name + " wrote on refusal");
            ++short;
        }
    }
    for (const [first, last] of ranges) {
        for (let i = first; i < last; ++i) {
            if (bytes[src + i] !== bytes[dst + i]) throw Error(name + " mismatched byte " + i);
        }
        ++fields;
    }
    ++copies;
}
if (copies !== 98 || fields !== 484) throw Error("unexpected schema change");
console.log(JSON.stringify({ copies, fields, short }));
