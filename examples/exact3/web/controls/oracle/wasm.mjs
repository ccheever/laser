import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const binary = readFileSync(process.argv[2]);
const {instance:{exports:k}} = await WebAssembly.instantiate(binary);
const start = Number(k.__heap_base.value);
k.memory.grow(16);
const ram = Buffer.from(k.memory.buffer);
let cursor, table, calls = 0;
function reset() { cursor = start + 128; table = start + 8; }
function slice(data) {
    const ptr = table;
    ram.writeUInt32LE(cursor, ptr);
    ram.writeUInt32LE(data.length, ptr+4);
    table += 8;
    if (Buffer.isBuffer(data)) {
        data.copy(ram,cursor);
        cursor += data.length;
    } else {
        for (const n of data) {ram.writeUInt32LE(n,cursor);cursor+=4;}
    }
    return ptr;
}
function run(name,...args) {
    ram.fill(0,start,start+8);
    assert.equal(k['laser_web_control_'+name](...args,start),0,name);
    calls++;
    return ram.readBigInt64LE(start);
}
function bytes(name,args,text) {
    const want=Buffer.from(text);
    for (const capacity of want.length ? [want.length,want.length-1] : [0]) {
        reset();
        const input=args.map(a=>Buffer.isBuffer(a)?slice(a):a);
        const at=cursor;
        const d=slice(Buffer.alloc(capacity,0xff));
        ram[cursor]=172;
        const got=run(name,...input,d);
        assert.equal(ram[cursor],172);
        assert.equal(Number(got),capacity===want.length ? capacity : -1,name);
        if (got>=0n) assert.deepEqual(ram.subarray(at,at+capacity),want);
    }
}
const records = file=>readFileSync('oracle/'+file,'utf8').trimEnd().split('\n');
for (const line of records('reader.tsv')) {
    const [a,b,c,s]=line.split('\t');
    assert.equal(BigInt.asUintN(64,run("reader_join",BigInt(a),BigInt(b))),BigInt(c));
    bytes('reader_input',[BigInt(c)],s==='-'?'':s);
    const x=BigInt(a), y=BigInt(b), z=BigInt(c);
    const choice=run('reader_choose',x&255n,x>>8n,y&255n,y>>8n);
    assert.equal(choice&255n,z&255n);
    if ((choice&255n)===1n || (choice&255n)===2n)
        assert.equal((choice&256n?y:x)>>8n,z>>8n);
    bytes('reader_value',[z&255n,z>>8n],s==='-'?'':s);
}
for (const line of records('hooks.jsonl').concat(records('probes.jsonl'))) {
    const [op,bits,node,reader,arg,want]=JSON.parse(line);
    const h=BigInt(bits);
    if (op===0) bytes('ordinary',[h],want);
    else if (op===1) bytes('bootstrap',[h,arg],want);
    else if (op===2) bytes('text',[h,arg],want);
    else if (op===3) bytes('history',[h,node],want);
    else if (op<20) bytes('ordinary_rows',[h,op-10],want);
    else if (op<30) bytes('text_rows',[h,BigInt(reader),op-20],want);
    else if (op===30) bytes('decision',[bits,arg],want);
    else if (op===31) {
        reset();
        const row=slice([bits,0,10,0,0,0,0,0]);
        const file=slice(Buffer.from("index.html"));
        const at=cursor, d=slice(Buffer.alloc(want.length));
        assert.equal(run("notes",row,file,d),BigInt(want.length));
        assert.equal(ram.toString('utf8',at,cursor),want);
    } else if (op===50) assert.equal(run('row_flags',h,arg),BigInt(want));
    else if (op===51) assert.equal(run('fresh',h,arg,(Number(want[0])>>1)&1,Number(want[0])>>2),BigInt(want[1]));
    else bytes('fragment',[h,op-40,arg],want);
    if (op===43) bytes('repair',[h,arg,Buffer.from(h&(1n<<25n) ? "&&!(n._offer&&!run)" : "")],want);
}
function compare(name,inputs,want,answer) {
    reset();
    const args=inputs.map(x=>Array.isArray(x)?slice(x):x);
    const at=cursor;
    const output=slice(want.map(()=>4294967295));
    assert.equal(Number(run(name,...args,output)),answer);
    for(let j=0;j<want.length;j++) assert.equal(ram.readUInt32LE(at+j*4),want[j]);
}
assert.equal(run('level'),BigInt(records('level.tsv')[0]));
for (const line of records('needs.jsonl')) {
    const [,doc,rows,want,union]=JSON.parse(line);
    compare('needs',[doc,rows],want,union);
    const index=[(union&512)?34:0,0,0,0,0,0];
    want.forEach((mask,id)=>{if(mask)index.push(id,mask,0,0,0)});
    compare('index',[union,34,want],index,index.length);
}
for (const line of records('admit.jsonl')) {
    const [,x,want]=JSON.parse(line);
    compare('admit',[x,x.map(()=>99)],want,want.length);
}
for (const line of records('reports.jsonl')) {
    const [rows,s,want]=JSON.parse(line);
    const expected=Buffer.from(want);
    for (const shortage of [0,1]) {
        reset();
        const data=slice(rows), text=slice(Buffer.from(s));
        const at=cursor, d=slice(Buffer.alloc(expected.length-shortage));
        ram[cursor]=172;
        assert.equal(run("json",data,text,d),shortage?-1n:BigInt(expected.length));
        assert.equal(ram[cursor],172);
        if (!shortage) assert.deepEqual(ram.subarray(at,cursor),expected);
    }
}
for (const line of records('cold.tsv')) {
    const [name,...args]=line.split(' ');
    const expected=args.pop()==='true';
    assert.equal(run(name,...args.map(Number)),expected?1n:0n,line);
    if (name==='unmatched') {
        reset();
        const [kind,v,arm]=args.map(Number);
        const nodes=slice([0,1]),arms=slice([0,0,kind,0,arm,17]);
        const cursor=slice([1,0,0,0,0]);
        const request=run('guard',nodes,arms,5,cursor);
        assert.equal(request,kind?17n:0n,line);
        const tag=run('value',...[[4,0],[1,0],[1,1],[3,0],[5,4]][v]);
        assert.equal(Number(tag),v);
        if (request) assert.equal(run('guard',nodes,arms,v,cursor),expected?-1n:0n,line);
    }
}
const tests=Object.keys(k).filter(n=>n.startsWith('laser_test_web_'));
for(const name of tests) {
    ram.writeUInt32LE(0,start);
    assert.equal(k[name](start),0,name);
    assert.equal(ram[start],1,name);
    calls++;
}
const result = {calls,bytes:binary.length,private:tests.length};
if (process.argv.includes('--events')) {
    // EventKind press, change and input. A route may lower input to press.
    // The saved route-input bit gives that press a reader only on text.
    let lowered = 0;
    for (const [kind,route] of [[0,0],[0,1],[1,0],[37,0]]) {
        ram.writeUInt32LE(0,start);
        assert.equal(k.laser_web_events_lower(kind,0,start),0);
        const row=ram.readUInt32LE(start);
        assert.equal(row&1,1);
        lowered++;
        const carried=(row>>>8)&255;
        const bits=Number(carried===1) | (Number(carried===2)<<1) | (route<<2);
        for (const text of [0,1]) {
            reset();
            const event=slice(Buffer.from([bits]));
            const expected=kind===37 || kind===1 || Boolean(route && text);
            assert.equal(run('listened',text,event),expected?1n:0n);
        }
    }
    result.event_lowerings=lowered;
    result.listener_checks=calls-result.calls;
}
console.log(JSON.stringify(result));
