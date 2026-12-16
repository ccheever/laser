// Rust str::lines drops a carriage return only as part of CRLF.
at=base
const trailingCR=slice(Buffer.alloc(4))
const used=call('documentation',text('x\r'),1,trailingCR)
assert.equal(read(trailingCR,used),'x\r\n')
