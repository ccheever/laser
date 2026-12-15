use crate::k;

pub struct Plan<'a> {
    log: Option<&'a dyn Keys>,
    inputs: &'a [&'a [Part]],
    families: &'a Families,
    state: [u64; 29],
    cursors: Vec<[u64; 4]>,
    pub fixed: Vec<(u32, u64)>,
    #[cfg(any(test, feature = "observe"))]
    pub(crate) seed: Seed,
    #[cfg(any(test, feature = "observe"))]
    pub(crate) work: u64,
}

pub struct Planned {
    state: [u64; 29],
    cursors: Vec<[u64; 4]>,
    fixed: Vec<(u32, u64)>,
    #[cfg(any(test, feature = "observe"))]
    seed: Seed,
    #[cfg(any(test, feature = "observe"))]
    work: u64,
}

impl<'a> Plan<'a> {
    pub fn suspend(self) -> Planned {
        Planned {
            state: self.state,
            cursors: self.cursors,
            fixed: self.fixed,
            #[cfg(any(test, feature = "observe"))]
            seed: self.seed,
            #[cfg(any(test, feature = "observe"))]
            work: self.work,
        }
    }

    pub fn restore(
        log: Option<&'a dyn Keys>,
        inputs: &'a [&'a [Part]],
        families: &'a Families,
        planned: Planned,
    ) -> Self {
        Self {
            log,
            inputs,
            families,
            state: planned.state,
            cursors: planned.cursors,
            fixed: planned.fixed,
            #[cfg(any(test, feature = "observe"))]
            seed: planned.seed,
            #[cfg(any(test, feature = "observe"))]
            work: planned.work,
        }
    }

    pub fn new(
        log: Option<&'a dyn Keys>,
        inputs: &'a [&'a [Part]],
        families: &'a Families,
    ) -> Self {
        Self {
            log,
            inputs,
            families,
            state: [0; 29],
            cursors: inputs.iter().map(|p| [p.len() as u64, 0, 0, 0]).collect(),
            fixed: Vec::new(),
            #[cfg(any(test, feature = "observe"))]
            seed: Seed::None,
            #[cfg(any(test, feature = "observe"))]
            work: 0,
        }
    }

    pub fn next(&mut self, mut remain: impl FnMut(&Part) -> bool) -> Option<Step> {
        let log = self.log;
        let inputs = self.inputs;
        let key = |s: &[u64]| -> &'a [u8] {
            let i = s[0] as usize;
            let j = s[1] as usize;
            if i == u32::MAX as usize {
                return log.unwrap().key(j);
            }
            let part = &inputs[i][j];
            if s[2] == 0 {
                &part.first
            } else {
                &part.last
            }
        };
        let s = &mut self.state;
        s[1] = log.map_or(0, |l| l.count() as u64);
        #[cfg(any(test, feature = "observe"))]
        {
            s[2] = self.seed as u64;
            s[20] = self.work;
        }
        let mut op = k::sw_plan_next(s, self.cursors.as_flattened_mut(), &[], &[], 0, &[]).unwrap();
        let mut extra = Vec::new();
        loop {
            #[cfg(any(test, feature = "observe"))]
            {
                self.work = s[20];
            }
            let (mut a, mut b, mut reply) = (&[][..], &[][..], 0);
            let mut short = [0; 3];
            let mut meta = &[][..];
            match op {
                0 => return None,
                1 => return Some(Step::Move(s[21] as usize, s[22] as usize)),
                2 => {
                    let mut parts = Vec::with_capacity(s[12] as usize);
                    for (i, p) in self.cursors.iter().enumerate() {
                        parts.extend((p[3] as usize..p[1] as usize).map(|j| (i, j)));
                    }
                    return Some(Step::Rewrite {
                        log: s[10] as usize..s[11] as usize,
                        parts,
                    });
                }
                10 => {
                    a = key(&s[21..]);
                    b = key(&s[24..]);
                }
                11 => reply = self.families.of(log.unwrap().key(s[21] as usize)) as u64,
                12 => {
                    let part = &inputs[s[21] as usize][s[22] as usize];
                    short.copy_from_slice(&[part.file.into(), part.offset, part.deletes]);
                    if self.fixed.is_empty() {
                        meta = &short;
                    } else {
                        extra.clear();
                        extra.extend(short);
                        for &(f, offset) in &self.fixed {
                            extra.extend([u64::from(f), offset]);
                        }
                        meta = &extra;
                    }
                }
                13 => reply = remain(&inputs[s[21] as usize][s[22] as usize]) as u64,
                _ => unreachable!(),
            }
            op = k::sw_plan_next(s, self.cursors.as_flattened_mut(), a, b, reply, meta).unwrap();
        }
    }
}
