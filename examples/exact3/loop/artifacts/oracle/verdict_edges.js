// A single untyped target ends exactly after the five-byte test/kind header.
const untyped=Buffer.concat([entry("Cargo.toml"),entry(""),one,entry("lib.rs"),entry("leaf"),Buffer.alloc(5)])
assert.equal(publish("true","",untyped,true)[0],0)
assert.equal(publish("sh -c '","",Buffer.alloc(0),true)[0],0)
const refusal=publish("cargo test --lib","",Buffer.alloc(0),true)
assert(refusal[0]>5)
assert.deepEqual(publish("cargo test --lib","",Buffer.alloc(0),true,undefined,refusal[0]),refusal)
