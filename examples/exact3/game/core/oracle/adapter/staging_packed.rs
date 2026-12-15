        let bits = &mut self.occupied[slot];
        let mut text = [0; 32];
        let plan = crate::gc::gc_stage_admit(bits, self.count, k, &mut text).unwrap();
        if plan.reason != 0 {
            static WHAT: std::sync::OnceLock<Box<str>> = std::sync::OnceLock::new();
            let reason = std::str::from_utf8(&text[..plan.reason as usize]).unwrap();
            let what = WHAT.get_or_init(|| reason.into());
            return Err(Unstaged::Row(DecodeError::Invalid { at: 0, what }));
        }
        assert_ne!(plan.words, 0);
        bits.resize(plan.words as usize, 0);
        let result = self.world.store.stage(&mut self.staged, slot, k, bytes);
        assert!(crate::gc::gc_stage_finish(bits, self.count, k, result.is_ok()).unwrap());
        result.map_err(Unstaged::Row)
