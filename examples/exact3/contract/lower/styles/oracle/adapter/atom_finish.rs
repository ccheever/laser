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
        kind: u32,
        value: &str,
        role: &str,
    ) -> Result<Vec<u8>, LowerError> {
        let size = cl_ffi::cl_styles_atom_capacity(
            u32::try_from(name.len()).unwrap(),
            u32::try_from(value.len()).unwrap(),
            u32::try_from(role.len()).unwrap(),
            u32::try_from(self.arena.len()).unwrap(),
            &self.state,
        )
        .unwrap();
        crate::tags::record("atom_capacity");
        assert_ne!(size, u32::MAX);
        let mut dst = vec![0; size as usize];
        let result = cl_ffi::cl_styles_atom_pack(
            name.as_bytes(),
            value.as_bytes(),
            role.as_bytes(),
            kind,
            &self.state,
            &self.arena,
            &mut dst,
        )
        .unwrap();
        crate::tags::record("atom_pack");
        assert_ne!(result, u64::MAX);
        dst.truncate(result as u32 as usize);
        if result >> 32 == 2 {
            let (id, detail) = std::str::from_utf8(&dst).unwrap().split_once('\0').unwrap();
            assert_eq!(id, "lower-atom-style");
            return err(
                "lower-atom-style",
                detail,
                self.spans[self.state[8] as usize],
            );
        }
        assert_eq!(result >> 32, 1);
        Ok(dst)
    }
}
