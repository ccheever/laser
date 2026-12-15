impl ScreenTemplate {
    pub fn compile(&self, version: u32) -> Result<CompiledScreen, TemplateError> {
        let (pool, rows) = (self.roots.pool.clone(), self.roots.words.clone());
        self.compile_rows(version, pool, rows, self.roots.cursor[2])
    }
    pub(crate) fn compile_rows(
        &self,
        version: u32,
        mut pool: Vec<u8>,
        rows: Vec<u64>,
        roots: u32,
    ) -> Result<CompiledScreen, TemplateError> {
        let n = rows.len() / 12;
        let used = pool.len();
        pool.resize(used + 261, 0);
        let mut tape = vec![0; 16 * n + 9];
        let mut named = vec![0; 2 * n];
        let mut skeleton_bytes = vec![0; (used + 512 + 64 * n).min(1048576)];
        let r = ffi::ss_screen_template_compile(
            &mut pool,
            used as u32,
            &rows,
            roots,
            version,
            self.envelope_digest,
            &mut tape,
            &mut named,
            &mut skeleton_bytes,
        )
        .unwrap();
        if r as u32 != 0 {
            let kind = r as u32;
            let word = tape[1];
            let name = if matches!(kind, 2 | 4) {
                let at = word as u32 as usize;
                std::str::from_utf8(&pool[at..at + (word >> 32) as usize]).unwrap()
            } else {
                ""
            };
            return Err(template_error(
                kind,
                tape[0] as u32,
                name,
                &self.screen_id,
                "",
            ));
        }
        skeleton_bytes.truncate((r >> 32) as usize);
        let skeleton_id = tape[1];
        let mut init_bytes = vec![0; 512];
        let init = ffi::ss_screen_builder_try_encode_init(
            self.screen_id.as_bytes(),
            self.title.as_bytes(),
            self.envelope_digest,
            false,
            &mut init_bytes,
        )
        .unwrap();
        if init as u32 != 0 {
            return Err(template_error(5, init as u32, "", &self.screen_id, ""));
        }
        init_bytes.truncate((init >> 32) as usize);
        let mut done_bytes = vec![0; 14];
        let done = ffi::ss_screen_done(skeleton_id, false, &mut done_bytes).unwrap();
        if done as u32 != 0 {
            return Err(template_error(5, done as u32, "", &self.screen_id, ""));
        }
        done_bytes.truncate((done >> 32) as usize);
        let mut stream_bytes =
            vec![0; 12 + init_bytes.len() + skeleton_bytes.len() + done_bytes.len()];
        let stream = ffi::ss_compiled_screen_encode_stream_with_deltas(
            &init_bytes,
            &skeleton_bytes,
            &[],
            &done_bytes,
            &[],
            true,
            &mut stream_bytes,
        )
        .unwrap();
        if stream as u32 != 0 {
            return Err(template_error(5, stream as u32, "", &self.screen_id, ""));
        }
        stream_bytes.truncate((stream >> 32) as usize);
        let mut slots = NamedSlotMap::new();
        let mut initial_values = BTreeMap::new();
        let string = |word: u64| {
            let at = word as u32 as usize;
            std::str::from_utf8(&pool[at..at + (word >> 32) as usize])
                .unwrap()
                .to_owned()
        };
        for (i, pair) in named.chunks_exact(2).enumerate() {
            if pair[0] != u64::MAX {
                slots.insert(string(pair[0]), i as u16);
                initial_values.insert(i as u16, ScalarValue::Str(string(pair[1])));
            }
        }
        // Rehydrate public wire objects after the K decoder has accepted the frame.
        let mut budget = exact_engine_wire::DecodeBudget::first_party_remote().track();
        let Frame::Skeleton { nodes, .. } =
            exact_sdui_wire::decode_x3rs(&skeleton_bytes, &mut budget).unwrap()
        else {
            unreachable!()
        };
        Ok(CompiledScreen {
            screen_id: self.screen_id.clone(),
            title: self.title.clone(),
            envelope_digest: self.envelope_digest,
            skeleton_id,
            version,
            init_bytes,
            skeleton_bytes,
            done_bytes,
            stream_bytes,
            nodes,
            slots,
            initial_values,
        })
    }
}
