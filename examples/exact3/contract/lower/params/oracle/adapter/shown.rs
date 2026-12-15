pub struct Shown {
    data: Vec<u8>,
    slots: Vec<u32>,
    lengths: Vec<u32>,
    local: bool,
}
impl Shown {
    /// Build the index of token spellings for this set of declarations.
    pub fn new(params: &[ParamToken]) -> Self {
        Self::with_names(params, false)
    }
    pub(crate) fn local(params: &[ParamToken]) -> Self {
        Self::with_names(params, true)
    }
    fn with_names(params: &[ParamToken], local: bool) -> Self {
        let data = cl_ffi::pairs(params.iter().map(|p| {
            (
                p.token.as_str(),
                if local {
                    p.param.name.as_str()
                } else {
                    p.full.as_str()
                },
            )
        }));
        let mut slots = vec![0; 5 * (2 * params.len() + 1)];
        let mut lengths = vec![0; params.len()];
        let count = cl_ffi::cl_params_shown_new(&data, &mut slots, &mut lengths).unwrap();
        assert!(count as usize <= lengths.len());
        lengths.truncate(count as usize);
        Self {
            data,
            slots,
            lengths,
            local,
        }
    }
    /// Render a diagnostic with the longest matching token names expanded.
    pub fn text(&self, message: &str) -> String {
        let mut dst = vec![0; message.len()];
        loop {
            let n = cl_ffi::cl_params_shown_text(
                message.as_bytes(),
                &self.data,
                &self.slots,
                &self.lengths,
                self.local,
                &mut dst,
            )
            .unwrap();
            if n != u32::MAX {
                return cl_ffi::string(dst, n);
            }
            dst.resize(2 * dst.len() + 1, 0);
        }
    }
}
