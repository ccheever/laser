    fn key_slots(&self) -> k::RcSlotTable {
        let headers: Vec<_> = self.slots.iter().map(|s| s.registered.header).collect();
        let mut snapshot = k::RcSlotTable::default();
        assert!(k::rc_keys_snapshot(
            self.identity, self.producer_of.next(), self.globals, &headers, &mut snapshot,
        ).unwrap(), "inconsistent renderer registration headers");
        snapshot
    }

    pub fn prepare_shader_keys(&self, keys: ShaderKeys) -> Result<PreparedKeys, String> {
        if !k::rc_prepare_keys(self.gpu.made_any()).unwrap() {
            return Err("shader keys are installed after a frame made a module; fix: install them before the first frame".into());
        }
        let slots = self.key_slots();
        let table = keys.encode();
        let mut answers = Vec::new();
        for slot in &self.slots {
            match key_of(&keys, &slot.registered, &slot.shader.text) {
                Ok(key) => {
                    answers.extend(0u32.to_le_bytes());
                    answers.extend(key.0);
                }
                Err(e) => {
                    answers.extend(u32::try_from(e.len()).unwrap().to_le_bytes());
                    answers.extend(e.as_bytes());
                }
            }
        }
        let mut state = k::RcPreparedKeys::default();
        let mut image = vec![0; usize::try_from(u32::try_from(table.len().checked_add(answers.len()).unwrap()).unwrap()).unwrap()];
        let result = k::rc_renderer_prepare_shader_keys(
            slots.renderer, slots.slots.try_into().unwrap(), &table, &answers, &mut state, &mut image,
        ).unwrap();
        assert_ne!(result, u64::MAX, "invalid staged shader rows");
        image.truncate(usize::try_from(u32::try_from(result & !(1u64 << 63)).unwrap()).unwrap());
        if result >> 63 != 0 {
            return Err(String::from_utf8(image).unwrap());
        }
        Ok(PreparedKeys { state, image })
    }

    pub fn commit_shader_keys(&mut self, prepared: PreparedKeys) {
        let PreparedKeys { state, image } = prepared;
        let slots = self.key_slots();
        let mut output = vec![0; usize::try_from(u32::try_from(slots.slots).unwrap().checked_mul(32).unwrap()).unwrap()];
        assert!(
            k::rc_key_commit(slots.renderer, slots.slots, state.renderer, state.slots as u64).unwrap()
                && k::rc_renderer_commit_shader_keys(
                    slots.renderer, slots.slots.try_into().unwrap(), &state, &image, &mut output,
                ).unwrap(),
            "shader keys prepared for another renderer's registrations; fix: prepare them on this renderer, after its last producer"
        );
        let keys = ShaderKeys::decode(&image).unwrap().0;
        let pixel = (state.pixel != 0).then(|| {
            let at = state.pixel as usize;
            ShaderKey(image[at..at+32].try_into().unwrap())
        });
        for (slot, key) in self.slots.iter_mut().zip(output.chunks_exact(32)) {
            slot.key = Some(ShaderKey(key.try_into().unwrap()));
        }
        self.gpu.pixel_key = pixel;
        self.keys = Some(keys);
    }
