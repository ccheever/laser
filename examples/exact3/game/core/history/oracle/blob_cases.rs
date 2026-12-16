
// Included in tests/content.rs. Use the actual registered Blob body,
// distinct from the user-defined Ledger decoder and destructor.
pub fn record_blob() {
    use exact_game_core::data::encode;
    for n in [0, 1, 13] {
        let mut sim = start::<Ordinary>(n);
        sim.hold_confirmation();
        let cp = sim.checkpoint();
        sim.edit(|w| w.resource_mut::<Blob>().bytes.push(99));
        let opened = cp.open();
        let saved = opened.save();
        let layout = save_layout(&saved);
        let header = &saved[layout.resource_entry];
        let id = u64::from_le_bytes(header[..8].try_into().unwrap());
        let mut w = exact_game_core::data::Writer::new();
        Blob::shape().encode(&mut w);
        let shape = w.into_bytes();
        assert_eq!(&header[9..], shape);
        let wire = encode(&*opened.world().resource::<Blob>());
        sim.restore(&cp).unwrap();
        assert_eq!(encode(&*sim.world().resource::<Blob>()), wire);
        assert!(Sim::load::<Ordinary>(&saved[..saved.len()-1]).is_err());
        println!("blob {id} {} {} {}", crate::hex(&saved), crate::hex(&shape), crate::hex(&wire));
    }
}
