use crate::k;

pub struct Cutter<'a> {
    families: &'a Families,
    lower: &'a [&'a [Part]],
    storage: Cut,
    #[cfg(any(test, feature = "observe"))]
    pub(crate) seed: Seed,
    #[cfg(any(test, feature = "observe"))]
    pub(crate) work: u64,
}

pub struct Cut {
    state: [u64; 16],
    lower: Vec<[u64; 2]>,
    last: Vec<u8>,
    units: Vec<[u64; 6]>,
    sources: Vec<[u64; 2]>,
    kept: Vec<u64>,
    out: VecDeque<Out>,
    #[cfg(any(test, feature = "observe"))]
    seed: Seed,
}

impl<'a> Cutter<'a> {
    pub fn suspend(mut self) -> Cut {
        #[cfg(any(test, feature = "observe"))]
        {
            self.storage.seed = self.seed;
            self.storage.state[7] = self.work;
        }
        self.storage
    }
    pub fn restore(families: &'a Families, lower: &'a [&'a [Part]], cut: Cut) -> Self {
        Self {
            families,
            lower,
            #[cfg(any(test, feature = "observe"))]
            seed: cut.seed,
            #[cfg(any(test, feature = "observe"))]
            work: cut.state[7],
            storage: cut,
        }
    }
    pub fn new(limits: Limits, families: &'a Families, lower: &'a [&'a [Part]]) -> Self {
        let mut state = [0; 16];
        state[0] = limits.cap;
        state[1] = limits.floor;
        Self::restore(
            families,
            lower,
            Cut {
                state,
                lower: lower.iter().map(|p| [p.len() as u64, 0]).collect(),
                last: Vec::new(),
                units: Vec::new(),
                sources: Vec::new(),
                kept: Vec::new(),
                out: VecDeque::new(),
                #[cfg(any(test, feature = "observe"))]
                seed: Seed::None,
            },
        )
    }
    pub fn resume(&mut self, last: &[u8], kept: &[usize]) {
        self.storage.last = last.to_vec();
        self.storage.kept = kept.iter().map(|n| *n as u64).collect();
        self.storage.state[5] = kept.len() as u64;
    }
    pub fn kept(&self) -> Vec<usize> {
        self.storage.kept[..self.storage.state[5] as usize]
            .iter()
            .map(|n| *n as usize)
            .collect()
    }
    pub fn row(&mut self, key: &[u8], bytes: u64) {
        self.feed(key, key, bytes, u32::MAX as u64, 0, false);
    }
    pub fn moved(&mut self, input: usize, index: usize, part: &Part) {
        self.feed(
            &part.first,
            &part.last,
            part.length.into(),
            input as u64,
            index as u64,
            false,
        );
    }
    pub fn finish(&mut self) {
        self.feed(&[], &[], 0, 0, 0, true);
    }
    pub fn take(&mut self) -> Option<Out> {
        self.storage.out.pop_front()
    }
    fn feed(&mut self, first: &[u8], last: &[u8], bytes: u64, input: u64, index: u64, done: bool) {
        let t = &mut self.storage;
        let s = &mut t.state;
        #[cfg(any(test, feature = "observe"))]
        {
            s[6] = self.seed as u64;
            s[7] = self.work;
        }
        let mut family = 0;
        if !done {
            family = self.families.of(first) as u64;
            let (mut a, mut b) = (&[][..], &[][..]);
            while k::sw_cut_gap(s, t.lower.as_flattened_mut(), &t.last, first, a, b).unwrap() == 1 {
                let p = &self.lower[s[12] as usize][s[13] as usize];
                (a, b) = (&p.first, &p.last);
            }
            t.last.clear();
            t.last.extend_from_slice(last);
        }
        #[cfg(any(test, feature = "observe"))]
        {
            self.work = s[7];
        }
        loop {
            match k::sw_cut_feed(
                s,
                t.units.as_flattened_mut(),
                t.sources.as_flattened_mut(),
                family,
                bytes,
                input,
                index,
                done,
            )
            .unwrap()
            {
                0 => return,
                1 => break,
                2 => t.units.push([0; 6]),
                3 => t.sources.push([0; 2]),
                _ => unreachable!(),
            }
        }
        loop {
            let op = k::sw_cut_settle(
                s,
                t.units.as_flattened_mut(),
                t.sources.as_flattened_mut(),
                &mut t.kept,
                done,
            )
            .unwrap();
            let out = match op {
                0 => return,
                1 => Out::Move(t.sources[0][0] as usize, t.sources[0][1] as usize),
                2 => Out::Write {
                    split: (s[9] != 0).then_some(s[10]),
                    from: t.sources[..s[8] as usize]
                        .iter()
                        .map(|&[a, b]| {
                            if a == u32::MAX as u64 {
                                Source::Rows(b as usize)
                            } else {
                                Source::Part(a as usize, b as usize)
                            }
                        })
                        .collect(),
                },
                3 => {
                    t.kept.push(0);
                    continue;
                }
                _ => unreachable!(),
            };
            t.out.push_back(out);
            assert!(
                k::sw_cut_release(s, t.units.as_flattened_mut(), t.sources.as_flattened_mut())
                    .unwrap()
            );
        }
    }
}
