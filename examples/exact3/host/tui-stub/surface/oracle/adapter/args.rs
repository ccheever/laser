struct Arguments {
    header: Vec<u64>,
    data: Vec<u64>,
    text: Vec<u8>,
}

impl Arguments {
    fn read(raw: &[u8], arity: usize) -> Result<Self, String> {
        use exact_plan::PlanError as E;
        let size = raw.len().min(64);
        let mut out = Self {
            header: vec![0; size],
            data: vec![0; size],
            text: vec![0; size],
        };
        for _ in 0..2 {
            let mut progress = [0; 4];
            let status = ffi::tui_args(
                raw,
                arity.try_into().unwrap(),
                &mut progress,
                &mut out.header,
                &mut out.data,
                &mut out.text,
            )
            .unwrap();
            let [_, x, y, n] = progress;
            let error = match status {
                0 => return Ok(out),
                1 => E::Truncated {
                    needed: x as usize,
                    available: y as usize,
                },
                10 => E::BadCount(x as u32),
                11 => E::BadUtf8,
                16 => E::UnknownValueTag(x as u8),
                17 => E::NonFiniteValue,
                18 => E::ValueTooDeep,
                0xfffffffe => return Err(format!("expected {arity} argument(s), got {n}")),
                0xfffffffd => {
                    out.header.resize(x as usize, 0);
                    out.data.resize(x as usize, 0);
                    out.text.resize(y as usize, 0);
                    continue;
                }
                _ => return Err("argument storage exhausted".into()),
            };
            return Err(format!("decode call args: {error:?}"));
        }
        Err("argument storage exhausted".into())
    }

    fn tag(&self, i: usize) -> u32 {
        (self.header[i] >> 32) as u32
    }
    fn range(&self, i: usize) -> std::ops::Range<usize> {
        let start = self.data[i] as usize;
        start..start + self.header[i] as u32 as usize
    }
    fn string(&self, i: usize) -> &str {
        std::str::from_utf8(&self.text[self.range(i)]).unwrap()
    }

    // Match Plan's Debug format only on a type mismatch. The ordinary
    // path builds JS heap objects directly from K's borrowed columns.
    fn diagnostic(&self, i: usize) -> PlanValue {
        match self.tag(i) {
            0 => PlanValue::Number(f64::from_bits(self.data[i])),
            1 => PlanValue::Bool(self.data[i] != 0),
            2 => PlanValue::str(self.string(i)),
            3 => PlanValue::Unit,
            4 => PlanValue::Option(None),
            5 => PlanValue::Option(Some(Rc::new(self.diagnostic(self.data[i] as usize)))),
            6 => PlanValue::list(self.range(i).map(|child| self.diagnostic(child)).collect()),
            7 => PlanValue::record(self.range(i).map(|child| self.diagnostic(child)).collect()),
            _ => unreachable!(),
        }
    }
}
