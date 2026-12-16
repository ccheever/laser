// Capture one ordinary ABI input per generated Rust entry. Only publish
// after the complete Wasm replay has compared it to its reference.
import {readFileSync,writeFileSync} from 'node:fs'
export function capture(k,file){
    const entries=JSON.parse(readFileSync(file))
    const rows={}
    const read=(buf,at,type)=>{
        switch(type){
            case 'bool': return buf[at]!==0
            case 'u8': return buf[at]
            case 'u32': return buf.readUInt32LE(at)
            case 'i32': return buf.readInt32LE(at)
            case 'u64': return buf.readBigUInt64LE(at).toString()
            case 'i64': return buf.readBigInt64LE(at).toString()
            default: throw Error(type)
        }
    }
    for(const [name,[types,result]] of Object.entries(entries)){
        const symbol='laser_'+name
        const call=k[symbol]
        k[symbol]=(...args)=>{
            const ram=Buffer.from(k.memory.buffer)
            const inputs=types.map((type,i)=>{
                if(!type.startsWith('&'))return type==='bool'?!!args[i]:String(args[i])
                const t=type.match(/\[(\w+)\]/)[1]
                const ptr=ram.readUInt32LE(args[i])
                const length=ram.readUInt32LE(args[i]+4)
                return Array.from({length},(_,j)=>read(ram,ptr+j*Number(t.slice(1))/8,t))
            })
            const status=call(...args)
            if(status!==0)throw Error(name)
            const value=read(Buffer.from(k.memory.buffer),args[args.length-1],result)
            rows[name]=[inputs,value]
            k[symbol]=call
            return status
        }
    }
    process.once('beforeExit',()=>writeFileSync(file,JSON.stringify(rows)))
}
