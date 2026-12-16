import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
// Reserve a page beyond the initial image for borrowed slices. The
// runtime may grow memory for arenas, invalidating each previous view.
const base=k.memory.grow(1)*65536
const ram=()=>Buffer.from(k.memory.buffer)
const bytes=h=>Buffer.from(h,'hex')
const words=s=>new Uint32Array(s===''?[]:s.split(',').map(Number))
let calls=0,skip=null
function call(name,args,size,kind='i64',initial=Buffer.alloc(size)){
    let row=base, ptr=base+128
    function pack(a){
        if(typeof a==='number')return a
        const span=row
        ptr=(ptr+7)&~7
        ram().writeUInt32LE(ptr,row)
        ram().writeUInt32LE(a.length,row+4)
        Buffer.from(a.buffer,a.byteOffset,a.byteLength).copy(ram(),ptr)
        row+=8
        ptr+=a.byteLength
        return span
    }
    const values=args.map(pack)
    assert.equal(initial.length,size)
    const output=pack(initial)
    const start=ram().readUInt32LE(output)
    const result=base+112
    ram().fill(0,result,result+8)
    ram()[ptr]=0xab
    if(kind==='words')ram().writeUInt32LE(size/4,output+4)
    if(kind==='i64'||kind==='words')values.push(output)
    if(name!==skip)assert.equal(k['laser_web_'+name](...values,result),0,name)
    assert.equal(ram()[ptr],0xab,name)
    calls++
    const n=kind==='i32'||name==='derives_pending'?ram().readInt32LE(result):Number(ram().readBigInt64LE(result))
    return {n,data:ram().subarray(start,ptr),issue:name==='leaf_updates_emit'?ram().readUInt32LE(ram().readUInt32LE(values[4])):0}
}
import {fields,orders} from './limits.mjs'
const focus=process.argv[3]
function replay(){
for(const line of readFileSync('oracle/vectors.tsv','utf8').trimEnd().split('\n')){
    const [op,...a]=line.split('\t')
    if(focus==='inputs' && op!=='order')continue
    if(focus==='visit' && op!=='field' && op!=='sensitive')continue
    const expected=bytes(a.pop())
    function compare(name,...args){
        const r=call(name,args,expected.length)
        assert.equal(r.n,expected.length,name)
        assert.deepEqual(r.data,expected,name)
        if(expected.length)assert.equal(call(name,args,expected.length-1).n,-1)
    }
    switch(op){
    case 'resource':compare('derives_resource',+a[0],+a[1],+(a[2]==='true'));break
    case 'order':{
        const args=[bytes(a[0]),words(a[1])]
        const size=4*expected.length
        const out=call('derives_inputs',args,size,'words',Buffer.alloc(size,0xff))
        assert.equal(out.n,expected.length)
        assert.deepEqual(out.data,Buffer.from(new Uint32Array(expected).buffer))
        assert.equal(call('derives_inputs',args,size-4,'words').n,-1)
        break
    }
    case 'sensitive':{
        const args=[bytes(a[0]),words(a[1]),bytes(a[2]),0]
        const out=call('derives_first_sensitive',args,expected.length,'i64',Buffer.alloc(expected.length,0xaa))
        assert.equal(out.n,+a[3])
        assert.deepEqual(out.data,expected)
        assert.equal(call('derives_first_sensitive',args,expected.length-1).n,-1)
        break
    }
    case 'runtime':compare('derive_emit',+a[0],+a[1]);break
    case 'leaf':{
        const args=[+a[0],+a[1],bytes(a[2]),words('0,2,12'),words('0')]
        if(+a[3]){
            const r=call('leaf_updates_emit',args,args[2].length+512)
            assert.equal(r.n,-3)
            compare('derives_hook_error',r.issue)
        }else compare('leaf_updates_emit',...args)
        break
    }
    case 'validation':compare('derives_validation',+a[0],+(a[1]==='true'),words(a[2]),words(a[3]),bytes(a[4]));break
    case 'call':compare('derives_call',+a[0],+a[1],2,3,Buffer.from('v,i'));break
    case 'definition':compare('derives_definition',+a[0],+a[1],Buffer.from('v,i'),Buffer.from('v'),Buffer.from('"label"'),Buffer.from('[s0,v]'),words('1,3'));break
    case 'project':compare('derives_project',bytes(a[0]),words(a[1]));break
    case 'field':assert.equal(call('derives_field',[bytes(a[2]),+a[0],+a[1]],0,'i32').n,expected[0]);break
    case 'graph':{
        const r=call('visit_writes',[+a[0],6,words(a[1]),words('0'),words('0')],5)
        assert.equal(r.n,+a[2])
        if(r.n>=0)assert.deepEqual(r.data,expected)
        break
    }
    default:throw Error(op)
    }
}
if(focus!=='inputs')fields(call,assert)
if(focus!=='visit')orders(call,assert)
if(focus==='inputs'||focus==='visit')return
audit(call,assert)
guards(call,assert)
leafGuards(call,assert)
tables(call,assert)
edges(call,assert)
boundaries(call,assert)
}
import {guards,leafGuards} from './guards.mjs'
import {audit} from './audit.mjs'
import {boundaries} from './extra.mjs'
import {refusal} from './refusal.mjs'
if(process.argv[3]==='refusal')refusal(call,assert)
else replay()
if(process.argv[3]==='skip'){
    const refused=[]
    for(const symbol of Object.keys(k).filter(s=>s.startsWith('laser_web_'))){
        skip=symbol.slice('laser_web_'.length)
        assert.throws(replay,{code:'ERR_ASSERTION'},'unchecked bypass '+symbol)
        refused.push(symbol.slice(6))
    }
    console.log(JSON.stringify(refused.sort()))
}else console.log(calls)
import {tables} from './tables.mjs'
import {edges} from './edges.mjs'
