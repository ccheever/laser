offset=base
const zero=(n,size=8)=>slice(Array(n).fill(0n),size)
const ptr=p=>bytes.readUInt32LE(p)
const small=(p,i=0)=>bytes.readUInt32LE(ptr(p)+4*i)
const string=(p,n)=>bytes.toString('utf8',ptr(p),ptr(p)+Number(n))
const absent=0xffffffffffffffffn, none=0xffffffffn
const bits=x=>{const b=Buffer.alloc(8);b.writeDoubleLE(x);return b.readBigUInt64LE()}
