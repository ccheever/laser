    pub fn as_str(self) -> &'static str {
        let mut bytes=[0;32];
        let n=cli_k::replacements::cli_fix_applicability_as_str(self as u32,&mut bytes).unwrap();
        match &bytes[..usize::try_from(n).unwrap()] {
            b"machine-applicable"=>"machine-applicable",
            b"possibly-wrong"=>"possibly-wrong",
            b"none"=>"none",
            _=>unreachable!("invalid static label"),
        }
    }
