pub struct Resolver<'a> {
    params: &'a [ParamToken],
    data: Vec<u8>,
    slots: Vec<u32>,
}

impl<'a> Resolver<'a> {
    fn buffers(params: &[ParamToken], identities: &[String]) -> (Vec<u8>, Vec<u32>) {
        let mut data = cl_ffi::pairs(params.iter().map(|p| (p.full.as_str(), p.token.as_str())));
        // A token may be empty. The reserved length marks only standalone identities.
        for id in identities {
            data.extend(u32::try_from(id.len()).unwrap().to_le_bytes());
            data.extend(u32::MAX.to_le_bytes());
            data.extend(id.as_bytes());
        }
        let slots = vec![0; 5 * (1 + 8 * params.len() + 2 * identities.len())];
        (data, slots)
    }
    /// Index the declarations and all component identities for this generation.
    pub fn new(params: &'a [ParamToken], identities: &[String]) -> Self {
        cl_ffi::trace_once!("params::Resolver::new");
        let (data, mut slots) = Self::buffers(params, identities);
        assert_eq!(
            cl_ffi::cl_params_resolver_new(&data, &mut slots).unwrap(),
            0
        );
        Resolver {
            params,
            data,
            slots,
        }
    }
    /// Return the first declaration, or the unknown or ambiguous name diagnostic.
    pub fn resolve(&self, name: &str) -> Result<&'a ParamToken, LowerError> {
        cl_ffi::trace_once!("params::Resolver::resolve");
        let mut dst = Vec::new();
        let mut m = [0; 3];
        loop {
            let status = cl_ffi::cl_params_resolver_resolve(
                &self.data,
                &self.slots,
                name.as_bytes(),
                &mut m,
                &mut dst,
            )
            .unwrap();
            match status {
                0 => return Ok(&self.params[m[0] as usize]),
                1 | 3 => {
                    return Err(LowerError {
                        id: if status == 1 {
                            "forma-param-unknown"
                        } else {
                            "forma-param-ambiguous"
                        },
                        message: cl_ffi::string(dst, m[1]),
                        span: Span::default(),
                    });
                }
                2 => dst.resize(128 + name.len() * 2 + self.data.len() + 2 * dst.len(), 0),
                _ => unreachable!(),
            }
        }
    }
    /// Recognize internal, full and short names including ambiguous short names.
    pub fn names_a_param(&self, name: &str) -> bool {
        cl_ffi::trace_once!("params::Resolver::names_a_param");
        cl_ffi::cl_params_resolver_names_a_param(&self.data, &self.slots, name.as_bytes()).unwrap()
    }
    fn entries(&self, design: &exact_forma::Design) -> (Vec<u32>, Vec<u8>) {
        cl_ffi::trace_once!("params::entries");
        let names = cl_ffi::pairs(design.params.iter().map(|e| (e.name.value.as_str(), "")));
        let mut dst = vec![0; names.len()];
        let output = 4 * design.params.len();
        let mut rows = vec![0; output + 2 * self.params.len()];
        loop {
            match cl_ffi::cl_params_entries(&self.data, &names, &self.slots, &mut rows, &mut dst)
                .unwrap()
            {
                0 => {
                    rows.truncate(output);
                    return (rows, dst);
                }
                2 => dst.resize(256 + 2 * dst.len(), 0),
                _ => unreachable!(),
            }
        }
    }
    /// Borrow the first design line for each successfully resolved token.
    pub fn lines<'d>(
        &self,
        design: &'d exact_forma::Design,
    ) -> std::collections::HashMap<&'a str, &'d exact_forma::Token> {
        let (rows, _) = self.entries(design);
        rows.chunks_exact(4)
            .zip(&design.params)
            .filter(|(r, _)| r[0] == 0)
            .map(|(r, e)| (self.params[r[1] as usize].token.as_str(), e))
            .collect()
    }
}
