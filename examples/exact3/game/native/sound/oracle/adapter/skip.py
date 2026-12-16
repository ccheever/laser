p=lib.parent/'ring.rs'
read='crate::k::ns_receive(&mut p,taken,sent,ring.slots.len() as u32,waits,value.is_some(),spins).unwrap()'
assert read in p.read_text()
p.write_text(p.read_text().replace(read,'4u32'))
cargo('--test','ring',refusal=True)
