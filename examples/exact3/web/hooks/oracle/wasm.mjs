import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const start=Number(k.__heap_base.value);
k.memory.grow(32);
let cursor, table, count=0;
function slice(data){
    const ram=Buffer.from(k.memory.buffer);
    const ptr=table;
    table+=8;
    ram.writeUInt32LE(cursor,ptr);
    ram.writeUInt32LE(data.length,ptr+4);
    if(Array.isArray(data)){
        for(const value of data){ram.writeUInt32LE(value,cursor);cursor+=4;}
    }else{
        data.copy(ram,cursor);
        cursor+=data.length;
    }
    cursor=(cursor+7)&~7;
    return ptr;
}
for(const file of ['vectors','observed'])
for(const line of readFileSync('oracle/'+file+'.tsv','utf8').split('\n').filter(Boolean)){
    const [op,a,b,n,s]=line.split('\t');
    const [name,...args]=op.replace(/^audit/,'').split(' ');
    const audit=Number(op.startsWith('audit'));
    for(const size of Number(n)>0?[Number(n),Number(n)-1]:[0]){
        table=start+8;
        cursor=start+256;
        const x=slice(Buffer.from(a,'hex')),y=slice(Buffer.from(b,'hex'));
        const text=str=>slice(Buffer.from(str));
        const id=slice([args.length>3?+args[3]:0,42]);
        const inputs={
            parts:()=>[x,y],error:()=>[x],owned:()=>[x,audit],literal:()=>[+args[0],audit],
            payload:()=>[+args[0],x,audit],remove:()=>[x],
            control:()=>[+args[0],BigInt(args[1]),+args[2],x,y,id],
            rows:()=>[BigInt(args[0]),BigInt(args[1]),+args[2],x],
            runtime:()=>[+args[0],text('node._press(e)'),text('in;'),y,y,y,text('inert;'),text('click;'),x,y],
        }[name]();
        const at=cursor;
        const dst=slice(Buffer.alloc(size,0xef));
        Buffer.from(k.memory.buffer)[at+size]=213;
        const fn=k[name==='control'?'laser_web_control_emit':'laser_web_hooks_'+name];
        assert.equal(fn(...inputs,dst,start),0,op);
        const ram=Buffer.from(k.memory.buffer);
        assert.equal(ram[at+size],213);
        assert.equal(Number(ram.readBigInt64LE(start)),size<Number(n)?-1:Number(n),op);
        if(size===Number(n))assert.deepEqual(ram.subarray(at,at+size),Buffer.from(s,'hex'),op);
        count++;
    }
}
console.log(JSON.stringify({calls:count}));
for(const name of Object.keys(k).filter(key=>key.startsWith('laser_test_web_hooks_'))){
    Buffer.from(k.memory.buffer).writeUInt32LE(0,start);
    assert.equal(k[name](start),0,name);
    assert.equal(Buffer.from(k.memory.buffer)[start],1,name);
}
