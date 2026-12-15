impl CompiledScreen {
    pub fn generate_rust_slot_constants(&self) -> String {
        let mut pool = vec![];
        let slots: Vec<_> = self.slots.keys().map(|n| span(&mut pool, n)).collect();
        let mut used = vec![0; slots.len()];
        let mut buf = vec![0; 128 + slots.len() * 64 + pool.len() * 8];
        let r = ffi::ss_compiled_screen_generate_rust_slot_constants(
            &pool, &slots, &mut used, &mut buf,
        )
        .unwrap();
        assert_eq!(r as u32, 0);
        buf.truncate((r >> 32) as usize);
        String::from_utf8(buf).unwrap()
    }
}
