const fs = require("node:fs");
const assert = require("node:assert/strict");
const m = new WebAssembly.Module(fs.readFileSync(process.argv[2]==="payloads"?"payloads.wasm":"assertions.wasm"));
const api = new WebAssembly.Instance(m).exports;
const out = api.memory.grow(2)*65536;
const data = new DataView(api.memory.buffer);
let cursor = out+8;

function loan(array) {
    const ptr=cursor;
    data.setUint32(ptr,ptr+8,true);
    data.setUint32(ptr+4,array.length,true);
    cursor+=8+Math.ceil(array.byteLength/8)*8;
    assert(cursor<=data.byteLength);
    const copy=new array.constructor(api.memory.buffer,ptr+8,array.length);
    copy.set(array);
    return {ptr,copy};
}
function call(name,...args) {
    data.setBigUint64(out,0n,true);
    const status=api[(name.startsWith("cl_")?"laser_":"laser_cli_")+name](...args.map(x=>x.ptr??x),out);
    assert.equal(status,0,name);
    return data.getUint32(out,true);
}
const bytes=n=>loan(new Uint8Array(n));
const words=n=>loan(new Uint32Array(n));
const hex=s=>loan(Uint8Array.from(Buffer.from(s,"hex")));
const bool=s=>s==="true"?1:0;
function payload(v) {
    require("./payload.js")(api,call,loan,words,bytes,hex,data,out,v);
}
payload();
if (process.argv[2]==="payloads") process.exit(0);
cursor=out+8;
const table=words(2048);
assert.equal(call("page_begin",table),1);
const start=cursor;
let count=0;
for (const line of fs.readFileSync("vectors.tsv","utf8").trimEnd().split("\n")) {
    cursor=start;
    const args=line.split("\t");
    const kind=args.shift();
    let expected=args.pop();
    if (kind==="refs") {
        const size=+expected;
        expected=args.pop();
        assert.equal(expected.length,2*size);
    }
    const [a,b,c,d,e,f,g]=args;
    const dst=bytes(2048);
    const stack=words(512);
    function write(name,...inputs) {
        call(name,...inputs,dst);
        const length=Number(data.getBigInt64(out,true));
        assert.equal(length,expected.length/2,line);
        return Buffer.from(dst.copy.subarray(0,length)).toString("hex");
    }
    function run() {
        switch (kind) {
            case "lease": {
                const ranges=loan(new BigUint64Array(b.length/16));
                call("page_list",hex(a),ranges);
                assert.equal(Buffer.from(ranges.copy.buffer,ranges.copy.byteOffset,ranges.copy.byteLength).toString("hex"),b);
                return data.getBigInt64(out,true);
            }
            case "links": {
                const ends=words(b.length/8), ids=words(b.length/8);
                new Uint8Array(ends.copy.buffer,ends.copy.byteOffset,ends.copy.byteLength).set(Buffer.from(b,"hex"));
                const text=hex(a);
                assert.equal(call("link_index",text,ends,ids),1);
                assert.equal(Buffer.from(ids.copy.buffer,ids.copy.byteOffset,ids.copy.byteLength).toString("hex"),d);
                call("link_query",text,ends,ids,hex(c));
                return data.getBigUint64(out,true);
            }
            case "payload": payload(a); return a;
            case "selection": {
                const fields=Buffer.from(b,"hex");
                const input=loan(new Uint32Array(fields.length/4));
                new Uint8Array(input.copy.buffer,input.copy.byteOffset,input.copy.byteLength).set(fields);
                const selected=words(input.copy.length/4);
                const n=call("cl_compile_route_pages_plan",hex(a),input,selected);
                assert.equal(n,+expected,line);
                assert.equal(Buffer.from(selected.copy.buffer,selected.copy.byteOffset,n*4).toString("hex"),c);
                return n;
            }
            case "select": return call("why_select",+a,hex(b),hex(c),hex(d));
            case "refs": return write("why_refs",hex(a),words(64));
            case "segment": return call("validate_segment",hex(a));
            case "typed": return call("validate_typed_param",hex(b),+a,hex("52656400626c756500"));
            case "credit":
                call("page_credit",+a,+b);
                return data.getBigUint64(out,true);
            case "pagepass": return write("pages_diagnostic",+a,+b,4097,hex(c),hex(d),hex(e),hex(f),hex("43686f696365"),hex("52656400626c756500"),hex("4261644f70636f6465"));
            case "pageerr": return write("page_error",+a,+b,hex(c),hex(d),hex(e),hex(f),hex("43686f696365"),hex("52656400626c756500"));
            case "path": {
                const h=table.copy, old=h[5];
                const code=call("eval_route_pages",+a,+b,0,hex(c),hex(d),bytes(0),table,dst);
                if (code) {
                    assert.equal(h[5],old);
                    assert.equal(h[3],+g);
                    assert.equal(Buffer.from(dst.copy.subarray(0,h[4])).toString("hex"),e);
                } else if (old!==h[5]) {
                    assert.equal(h[5],old+4+f.length/2);
                    assert.equal(Buffer.from(h.subarray(old+4,h[5])).toString("hex"),f);
                } else assert.notEqual(+a,2);
                return code;
            }
            case "compare": return call("assert_compare",hex(a),hex(b));
            case "format": return write("format_value",hex(a),stack);
            case "assert": return write("eval_asserts",hex(a),hex(b??""),stack);
            case "slot": case "derive": return !!call("assert_"+kind,hex(a));
            case "finite": return !!call("value_is_finite",hex(a));
            case "lift": return call("assert_lifted",hex(a),hex("616374"),0);
            case "effect": return call("assert_effect",hex(a),hex("6e6176"),bool(b),bool(c));
            case "turnerr": return write("turn_error",+a,+b,+c,hex(d),hex(e),hex(f),hex(g),stack);
            case "turn": return call("eval_scenarios",+a,1);
            case "snapshot": {
                const slots=[a,b], state=words(6);
                assert.equal(call("scenario_begin",2,loan(Uint32Array.of(0,1)),state),1);
                slots[call("scenario_store",0,state)]=c;
                const prev=slots[call("scenario_read",0,state)];
                slots[call("scenario_store",1,state)]=prev;
                assert.equal(call("scenario_resume",1,state),1);
                assert.equal(slots[call("scenario_read",1,state)],expected);
                assert.equal(call("scenario_resume",1,state),2);
                assert.equal(slots[call("scenario_read",0,state)],d);
                return slots[call("scenario_read",1,state)];
            }
            case "message": return write("format_snapshot",hex(a),hex(b),bool(c),stack);
            case "blast": return write("why_blast",hex(a),hex(b),hex(c),bytes(1024),bytes(128));
            case "preview": return write("previews_json",hex(a),hex(b),stack);
            default: throw Error(kind);
        }
    }
    assert.equal(String(run()),expected,line);
    count++;
}
console.log(count+" wasm comparisons");
