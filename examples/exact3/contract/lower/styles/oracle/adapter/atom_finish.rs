use super::*;
pub(crate) struct AtomStyle {
    state: Vec<u64>,
    arena: Vec<u8>,
    spans: Vec<Span>,
}
impl Default for AtomStyle {
    fn default() -> Self {
        Self {
            state: vec![0; 13],
            arena: vec![],
            spans: vec![],
        }
    }
}
impl AtomStyle {
    fn apply(&mut self, plan: &[u64], payload: &str, span: Span, reply: u32) {
        let handle = u32::try_from(self.spans.len()).unwrap();
        self.spans.push(span);
        self.state.resize(13 + 4 * (self.state[1] as usize + 5), 0);
        self.arena.resize(self.state[0] as usize + payload.len(), 0);
        assert!(cl_ffi::cl_styles_atom_store(
            plan,
            payload.as_bytes(),
            handle,
            reply,
            &mut self.state,
            &mut self.arena
        )
        .unwrap());
        crate::tags::record("atom_store");
    }

    pub(crate) fn finish(
        &self,
        name: &str,
        row: &mut Map<String, Value>,
    ) -> Result<Vec<(&'static str, Vec<u8>)>, LowerError> {
        let mut border = [0];
        let mut message = vec![0; name.len() + 640];
        let result =
            cl_ffi::cl_styles_atom_summary(name.as_bytes(), &self.state, &mut border, &mut message)
                .unwrap();
        crate::tags::record("atom_finish");
        let size = result as u32;
        match result >> 32 {
            1 => {
                for (i, key) in ["padding", "iconSize", "gap"].iter().enumerate() {
                    if size & (1 << i) != 0 {
                        let word = self.state[2 + i];
                        let start = word as u32 as usize;
                        let value =
                            std::str::from_utf8(&self.arena[start..start + (word >> 32) as usize])
                                .unwrap();
                        row.insert((*key).into(), json!(value));
                    }
                }
                if size & 8 != 0 {
                    row.insert("border".into(), json!(f64::from_bits(border[0])));
                }
            }
            2 => {
                let (id, detail) = std::str::from_utf8(&message[..size as usize])
                    .unwrap()
                    .split_once('\0')
                    .unwrap();
                assert_eq!(id, "lower-atom-style");
                return err(
                    "lower-atom-style",
                    detail,
                    self.spans[self.state[8] as usize],
                );
            }
            _ => panic!("invalid measured atom fields"),
        }
        let mut paint = vec![];
        for slot in 0..3 {
            let mut rows = vec![0; 4 * self.arena.len() + 10 * self.state[1] as usize];
            let entry =
                cl_ffi::cl_styles_atom_rows(&self.state, &self.arena, slot, &mut rows).unwrap();
            crate::tags::record("atom_rows");
            if entry == 0 {
                break;
            }
            assert_ne!(entry, u64::MAX);
            rows.truncate(entry as u32 as usize);
            paint.push((["", "hover", "checked"][(entry >> 32) as usize - 1], rows));
        }
        Ok(paint)
    }
}
