p=lib.parent/'ring.rs'
p.write_text(p.read_text().replace('crate::k::ns_recv(taken as u64,ring.sent.load(Ordering::Acquire) as u64).unwrap()','false'))
cargo('--test','ring',refusal=True)
