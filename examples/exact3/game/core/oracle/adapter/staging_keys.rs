        let mut text = [0; 32];
        let n = self.occupied.admit(selected, self.count, k, &mut text).unwrap();
        assert_ne!(n, u32::MAX, "invalid staged row");
        if n != 0 {
            static WHAT: std::sync::OnceLock<Box<str>> = std::sync::OnceLock::new();
            let reason = std::str::from_utf8(&text[..n as usize]).unwrap();
            let what = WHAT.get_or_init(|| reason.into());
            return Err(Unstaged::Row(DecodeError::Invalid { at: 0, what }));
        }
        let result = self.world.store.stage(&mut self.staged, slot, k, bytes);
        assert!(self.occupied.finish(selected, self.count, k, result.is_ok()).unwrap());
        result.map_err(Unstaged::Row)
