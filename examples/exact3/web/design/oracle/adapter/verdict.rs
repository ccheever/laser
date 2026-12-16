#[derive(Clone, Default)]
pub(crate) struct Verdicts {
    names: Vec<u8>,
    sizes: Vec<u32>,
    seen: Vec<u8>,
    totals: [u64; 3],
}

impl Verdicts {
    fn push(&mut self, file: &str, same: u8, cost: u64) {
        self.names.resize(self.names.len() + file.len(), 0);
        self.sizes.push(0);
        self.seen.push(0);
        let status = k::web_design_verdict(
            file.as_bytes(),
            same,
            cost,
            &mut self.names,
            &mut self.sizes,
            &mut self.seen,
            &mut self.totals,
        )
        .unwrap();
        assert_eq!(status, 0);
        self.names.truncate(self.totals[1] as usize);
        self.sizes.truncate(self.totals[0] as usize);
        self.seen.truncate(self.totals[0] as usize);
    }
}

impl Verdicts {
    fn decisions(&self) -> Decisions {
        let mut pos = 0;
        self.sizes
            .iter()
            .zip(&self.seen)
            .map(|(n, v)| {
                let start = pos;
                pos += *n as usize;
                (
                    std::str::from_utf8(&self.names[start..pos])
                        .unwrap()
                        .to_owned(),
                    *v != 0,
                )
            })
            .collect()
    }
}
