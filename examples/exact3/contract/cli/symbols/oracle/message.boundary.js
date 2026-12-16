// The shared empty string may begin in the header itself.
assert.equal(invoke('symbol_message',words(0,0,bad),0).length,0)
assert.equal(invoke('symbol_message',words(3,12,bad,0),0),-2)
const marker=Buffer.from('; did you mean \x60')
const atEnd=Buffer.concat([words(1,12,bad,marker.length),marker])
assert.equal(invoke('symbol_message',atEnd,0).length,0)
