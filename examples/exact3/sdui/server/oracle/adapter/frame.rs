impl ScreenBuilder {
    pub fn try_encode_init(&self) -> Result<Vec<u8>, WireError> {
        let mut dst = vec![0; 512];
        let r = ss_bindings::ffi::ss_screen_builder_try_encode_init(
            self.screen_id.as_bytes(),
            self.title.as_bytes(),
            self.envelope_digest,
            false,
            &mut dst,
        )
        .unwrap();
        if r as u32 != 0 {
            return Err(WireError::BudgetExceeded);
        }
        dst.truncate((r >> 32) as usize);
        Ok(dst)
    }
    pub fn try_encode_slot_delta(
        skeleton_id: u64,
        seq: u64,
        patches: Vec<(u16, ScalarValue)>,
    ) -> Result<Vec<u8>, WireError> {
        let mut pool = vec![];
        let mut tape = vec![];
        for (i, v) in &patches {
            tape.push(*i as u64);
            tape.extend(crate::template::scalar(&mut pool, v));
        }
        let mut dst = vec![0; 67584];
        let r = ss_bindings::ffi::ss_screen_builder_try_encode_slot_delta(
            skeleton_id,
            seq,
            &pool,
            &tape,
            &mut dst,
        )
        .unwrap();
        if r as u32 != 0 {
            return Err(WireError::BudgetExceeded);
        }
        dst.truncate((r >> 32) as usize);
        Ok(dst)
    }
}
