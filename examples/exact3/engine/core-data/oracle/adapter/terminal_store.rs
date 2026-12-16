
// Only the borrowed Book slice requires a stable Rust view. The K session
// owns the linked row index, membership search and current sample.
pub(super) struct Samples {
    store: core::cell::RefCell<crate::k::owner::host::Session>,
    view: Box<[usize]>,
    pub project: Project,
}

impl Samples {
    pub(super) fn new(sample: Sample, project: Project) -> Self {
        let mut store = crate::k::owner::host::Session::new(1).unwrap();
        store.create(0).unwrap();
        let mut state = Self { store: store.into(), view: Default::default(), project };
        assert!(state.install(&sample));
        state
    }

    pub(super) fn push(&mut self, row:usize) {
        assert!(self.store.get_mut().link_terminal(0,row as u64).unwrap());
    }

    pub(super) fn publish(&mut self) {
        let store=self.store.get_mut();
        let mut ids=vec![0;store.terminal_count(0).unwrap() as usize];
        assert!(store.terminal_rows_copy(0,&mut ids).unwrap());
        self.view=ids.into_iter().map(|i|i.try_into().unwrap()).collect();
    }

    #[cfg(test)]
    pub(super) fn link(&mut self, row:usize) {
        self.push(row);
        self.publish();
    }

    pub(super) fn rows(&self) -> &[usize] { &self.view }

    pub(super) fn contains(&self, index: usize) -> bool {
        self.store.borrow_mut().terminal_contains(0, index as u64).unwrap()
    }

    pub(super) fn sample(&self) -> Sample {
        let mut store = self.store.borrow_mut();
        let mut bytes = vec![0; store.sample_len(0).unwrap() as usize];
        let mut fields = [0; 5];
        assert!(store.read_terminal(0, &mut bytes, &mut fields).unwrap());
        let [mode, images, colors, log, seq] = fields;
        let (mode, rest) = bytes.split_at(mode as usize);
        let (images, printed) = rest.split_at(images as usize);
        Sample {
            mode: core::str::from_utf8(mode).unwrap().into(),
            images: core::str::from_utf8(images).unwrap().into(),
            printed: core::str::from_utf8(printed).unwrap().into(),
            colors: colors.try_into().unwrap(), log, seq,
        }
    }

    pub(super) fn install(&mut self, sample: &Sample) -> bool {
        match self.store.get_mut().replace_terminal(0, sample.mode.as_bytes(),
            sample.images.as_bytes(), sample.printed.as_bytes(), sample.colors.into(),
            sample.log, sample.seq).unwrap() {
            0 => false,
            1 => true,
            _ => panic!("terminal sample exceeds K storage"),
        }
    }

    pub(super) fn replace(&mut self, sample: Sample) -> Option<Sample> {
        let previous = self.sample();
        self.install(&sample).then_some(previous)
    }
}
