struct PageStore {
    words: Vec<u32>,
    path: Vec<u8>,
}

impl PageStore {
    fn new() -> Self {
        let mut words = vec![0; 512];
        assert!(cli_k::cli_page_begin(&mut words).unwrap());
        Self { words, path: vec![0; 64] }
    }

    fn submit(&mut self, mode: u32, owner: usize, pattern: &str, kind: u32, raw: &str, variants: &[u8]) -> u32 {
        loop {
            let code = cli_k::cli_eval_route_pages(mode, owner.try_into().unwrap(), kind,
                pattern.as_bytes(), raw.as_bytes(), variants, &mut self.words, &mut self.path).unwrap();
            if code != 18 { return code; }
            self.words.resize(self.words.len().checked_mul(2).unwrap(), 0);
            self.path.resize(self.path.len().checked_mul(2).unwrap(), 0);
        }
    }

    fn url(&self) -> &str {
        std::str::from_utf8(&self.path[..self.words[4] as usize]).unwrap()
    }
}

fn param(ty: Option<&RouteParamKindAst>, file: &File) -> (u32, Vec<u8>) {
    use RouteParamKindAst::*;
    let mut variants = Vec::new();
    let tag = match ty {
        None | Some(Text) => 0,
        Some(SafeUint) => 1,
        Some(SafeInt) => 2,
        Some(Bool) => 3,
        Some(Enum(name)) => {
            if let Some(decl) = file.enums.iter().find(|e| e.name == *name) {
                for v in &decl.variants {
                    variants.extend_from_slice(v.name.as_bytes());
                    variants.push(0);
                }
            }
            4
        }
    };
    (tag, variants)
}
