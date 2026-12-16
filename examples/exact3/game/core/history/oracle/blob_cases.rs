
// Included in tests/content.rs. Use the actual registered Blob body,
// distinct from the user-defined Ledger decoder and destructor.
pub fn record_blob() {
    use exact_game_core::data::encode;
    for n in [0, 1, 13, 512] {
        let mut sim = start::<Ordinary>(n);
        sim.hold_confirmation();
        let cp = sim.checkpoint();
        sim.edit(|w| w.resource_mut::<Blob>().bytes.push(99));
        let opened = cp.open();
        let saved = opened.save_uncompressed();
        let layout = save_layout(&saved);
        let header = &saved[layout.resource_entry.clone()];
        let id = u64::from_le_bytes(header[..8].try_into().unwrap());
        let mut w = exact_game_core::data::Writer::new();
        Blob::shape().encode(&mut w);
        let shape = w.into_bytes();
        assert_eq!(&header[9..], shape);
        let wire = encode(&*opened.world().resource::<Blob>());
        sim.restore(&cp).unwrap();
        assert_eq!(encode(&*sim.world().resource::<Blob>()), wire);
        assert!(Sim::load::<Ordinary>(&saved[..saved.len()-1]).is_err());
        let record = |bytes: &[u8], packed: bool, accepted: bool| {
            println!("blob {id} {packed} {accepted} {} {} {}", crate::hex(bytes), crate::hex(&shape), crate::hex(&wire));
        };
        record(&saved, false, true);
        if n == 512 {
            let compact = exact_game_core::compact_save(&saved).unwrap();
            assert_eq!(opened.save(), compact);
            assert_eq!(compact[layout.resource_entry.start + 8], 2);
            let restored = Sim::load::<Ordinary>(&compact).unwrap();
            assert_eq!(encode(&*restored.world().resource::<Blob>()), wire);
            record(&compact, true, true);
        }
        if n == 1 {
            // The inspection path rejects an unordered directory.
            let mut other = header.to_vec();
            other[..8].copy_from_slice(&(id + 1).to_le_bytes());
            let mut unsorted = saved.clone();
            let at = layout.resource_value;
            unsorted.splice(at..at, saved[at..at + 5 + wire.len()].iter().copied());
            let start = layout.resource_entry.start;
            unsorted.splice(start..start, other);
            unsorted[layout.resource_count..start].copy_from_slice(&2u32.to_le_bytes());
            assert!(Sim::inspect(&unsorted).is_err());
            record(&unsorted, false, false);
        }
    }
}
