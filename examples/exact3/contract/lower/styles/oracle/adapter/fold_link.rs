// The graph and the first occurrence of each distinct name live until
// the last pending call is patched. Only K writes or migrates the index.
#[derive(Default)]
pub(crate) struct Roots<const COMPUTED: bool> {
    names: Vec<u8>,
    slots: Vec<u64>,
}

impl<const COMPUTED: bool> Roots<COMPUTED> {
    pub(crate) fn previous(&mut self, data: &[u8], at: usize, name: &str) -> Option<u32> {
        if self.slots.is_empty() {
            self.slots.resize(17, 0);
        }
        let start = self.names.len();
        self.names.extend_from_slice(name.as_bytes());
        loop {
            let link = if COMPUTED {
                cl_ffi::cl_styles_computed_link
            } else {
                cl_ffi::cl_styles_fold_link
            };
            let code = link(
                data,
                &self.names,
                u32::try_from(start).unwrap(),
                u32::try_from(at).unwrap(),
                &mut self.slots,
            ).unwrap();
            crate::tags::record(if COMPUTED { "computed_link" } else { "fold_link" });
            match code >> 32 {
                0 => return None,
                1 => {
                    self.names.truncate(start);
                    crate::tags::record(if COMPUTED { "computed_reuse" } else { "fold_reuse" });
                    return Some(code as u32);
                }
                2 => {
                    let mut next = vec![0; self.slots.len().checked_mul(2).unwrap() - 1];
                    assert!(cl_ffi::cl_styles_fold_grow(&self.names, &self.slots, &mut next).unwrap());
                    crate::tags::record(if COMPUTED { "computed_grow" } else { "fold_grow" });
                    self.slots = next;
                }
                _ => panic!("invalid fold name index"),
            }
        }
    }
}
