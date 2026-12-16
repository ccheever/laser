import fs from 'node:fs'
import assert from 'node:assert/strict'

export function checkController(k) {
    const p=k.memory.grow(1)*65536, s=p+8, row=p+24, bytes=p+48
    const m=Buffer.from(k.memory.buffer)
    const [inputs,groups]=JSON.parse(fs.readFileSync('controller.json'))
    const words=(at,n)=>Array.from({length:n},(_,i)=>m.readUInt32LE(at+i*4))
    m.writeUInt32LE(bytes,p)
    let calls=0
    const check=rc=>{assert.equal(rc,0);calls++}
    for(const [size,fields,want] of inputs){
        fields.forEach((x,i)=>m.writeUInt32LE(x,bytes+i*4))
        m.writeUInt32LE(fields.length,p+4)
        check(k.laser_xcli_fix_selection(size,p,row))
        assert.deepEqual(words(row,4),want)
    }
    for(const [packet,requests] of groups){
        Buffer.from(packet).copy(m,bytes)
        m.writeUInt32LE(packet.length,p+4)
        check(k.laser_xcli_fix_decisions(p,s))
        assert.deepEqual(words(s,3),[requests.length,0,4])
        for(const [i,want] of requests.entries()){
            check(k.laser_xcli_fix_request(s,p,i,row))
            assert.deepEqual(words(row,4),want)
            assert.deepEqual(words(s,3),[requests.length,i+1,want[3]])
        }
        check(k.laser_xcli_fix_request(s,p,requests.length,row))
        assert.equal(words(row,4)[2],0)
    }
    return calls
}
