fn file_error(code: u32) -> Option<Refusal> {
    match code {
        0 => None,
        2 => Some(Refusal::ShortRead),
        3 => Some(Refusal::NoSpace),
        4 => Some(Refusal::Host("injected file call failure".into())),
        _ => panic!("bad fault seed or file status {code}"),
    }
}

impl Kind {
    fn calls(self, call: Call) -> bool {
        fh_k::fh_fault_matches(self as u32 + 1, call as u32).unwrap()
    }
    fn refusal(self) -> Refusal {
        file_error(fh_k::fh_fault_refusal(self as u32 + 1).unwrap()).unwrap()
    }
}

impl Fault {
    fn model(
        &self,
        kind: Call,
        file: u32,
        at: u64,
        length: u64,
        apply: impl FnOnce(&mut Files) -> Result<(), Refusal>,
    ) -> u32 {
        let mut t = self.0.borrow_mut();
        let (index, seed) = t.seed.map_or((0, 0), |(i, k)| (i as u64, k as u32 + 1));
        let mut state = fh_k::FhFault {
            calls: t.calls.len().try_into().unwrap(),
            files: 0,
            at: index,
            kind: seed,
            injected: t.injected.into(),
            torn: t.torn_bytes as u64,
        };
        let code = fh_k::fh_fault_step(&mut state, kind as u32, file, at, length).unwrap();
        let refusal = file_error(code);
        t.calls.push(kind);
        assert_eq!(state.calls as usize, t.calls.len());
        t.injected = state.injected != 0;
        t.torn_bytes = state.torn.try_into().unwrap();
        if let Some(error) = &refusal {
            t.files.fail_at(state.calls as usize, error.clone());
        }
        let answer = apply(&mut t.files);
        if let Some(error) = refusal {
            assert_eq!(answer, Err(error));
        }
        code
    }

    pub fn step(
        &self,
        kind: Call,
        apply: impl FnOnce(&mut Files) -> Result<(), Refusal>,
    ) -> Option<Refusal> {
        file_error(self.model(kind, 0, 0, 0, apply))
    }

    pub fn write<'a>(
        &self,
        file: FileNumber,
        at: u64,
        bytes: &'a [u8],
    ) -> (&'a [u8], Option<Refusal>) {
        let code = self.model(Call::Write, file, at, bytes.len() as u64, |files| {
            files.write(file, at, bytes)
        });
        let n = fh_k::fh_fault_visible(code, at, bytes.len() as u64).unwrap();
        (&bytes[..n as usize], file_error(code))
    }
}
