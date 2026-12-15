// The host supplies occurrences in source order. K groups equal keys
// and returns the first representative of each equivalence class.
#[derive(Default)]
pub(crate) struct Occurrences {
    pool: Vec<u8>,
    ends: Vec<u32>,
}

impl Occurrences {
    pub(crate) fn add(&mut self, data: &[u8]) -> u32 {
        let at = self.ends.len() as u32;
        self.pool.extend_from_slice(data);
        self.ends.push(self.pool.len().try_into().unwrap());
        at
    }

    pub(crate) fn span(&mut self, s: contract_syntax::Span) -> u32 {
        for word in [s.line, s.col, s.end_col, s.source_id] {
            self.pool.extend_from_slice(&word.to_le_bytes());
        }
        self.add(&[])
    }

    pub(crate) fn resolve(&self, lexical: bool) -> (Vec<u32>, Vec<u32>) {
        let n = self.ends.len();
        let mut ids = vec![0; 2 * n];
        let count =
            cl_ffi::ffi::cl_components_catalog(&self.pool, &self.ends, lexical, &mut ids).unwrap();
        assert_ne!(count, u32::MAX);
        let mut reps = ids.split_off(n);
        reps.truncate(count as usize);
        (ids, reps)
    }
}

impl Occurrences {
    pub(crate) fn link(&self, split: usize, first: bool) -> Vec<u32> {
        let (ids, reps) = self.resolve(false);
        let mut links = vec![0; ids.len() - split];
        assert_eq!(
            cl_ffi::ffi::cl_components_link(
                &ids,
                split as u32,
                first,
                &mut vec![0; reps.len()],
                &mut links
            )
            .unwrap(),
            0
        );
        links
    }
}

impl Occurrences {
    pub(crate) fn groups(&self, split: usize) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let (mut ids, reps) = self.resolve(false);
        let mut starts = vec![0; reps.len() + 1];
        let mut order = vec![0; ids.len() - split];
        assert_eq!(
            cl_ffi::ffi::cl_components_groups(&ids[split..], &mut starts, &mut order).unwrap(),
            0
        );
        ids.truncate(split);
        (ids, starts, order)
    }
    fn site(&mut self, name: &str, sp: Span) -> u32 {
        self.pool.extend_from_slice(name.as_bytes());
        self.span(sp)
    }
}
