// Both error text IDs point to the same one-byte string in the header.
const exactly=Buffer.alloc(60)
exactly[0]=exactly[8]=1
assert.equal(invoke('symbol_retry',exactly,1).toString(),'S')
