const base=Buffer.from(cases.find(([kind,p])=>p[8]===1)[1])
for (const [offset,value] of [[0,0],[0,2],[4,2],[8,2],[12,999],[16,999],[36,999],[40,999]]) {
    const bad=Buffer.from(base)
    bad.writeUInt32LE(value,offset)
    assert.equal(invoke("symbol_retry",bad,1),-2)
}
const short=Buffer.alloc(36)
short[0]=short[8]=1
assert.equal(invoke("symbol_retry",short,1),-2)
