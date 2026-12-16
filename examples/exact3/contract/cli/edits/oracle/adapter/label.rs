    pub fn as_str(self) -> &'static str {
        use std::sync::OnceLock;
        static LABELS: [OnceLock<String>;3]=[const { OnceLock::new() };3];
        let tag=self as usize;
        LABELS[tag].get_or_init(||{
            let mut label=vec![0;32];
            let n=cli_k::replacements::cli_fix_applicability_as_str(tag as u32,&mut label).unwrap();
            label.truncate(usize::try_from(n).unwrap());
            String::from_utf8(label).unwrap()
        })
    }
