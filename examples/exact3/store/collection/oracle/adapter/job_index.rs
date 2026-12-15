#[derive(Default)]
pub(crate) struct Jobs {
    #[cfg(test)]
    view: std::sync::OnceLock<std::collections::BTreeMap<u32, std::collections::BTreeMap<u64, ()>>>,
    index: Vec<u64>,
    data: Vec<u8>,
}
impl Jobs {
    fn grow(&mut self, status: u32) -> bool {
        match status {
            1 => self.index.resize((self.index.len() * 2).max(12), 0),
            2 => self.data.resize((self.data.len() * 2).max(128), 0),
            _ => return false,
        }
        true
    }
    pub(crate) fn put(
        &mut self,
        id: u32,
        generation: u64,
        raw: &[u8],
        pressure: bool,
        remove: bool,
    ) -> Result<(), Refusal> {
        #[cfg(test)]
        self.view.take();
        loop {
            let r = col_boundary::col_jobs_put(
                &mut self.index,
                &mut self.data,
                id,
                generation,
                raw,
                pressure,
                remove,
            )
            .unwrap();
            if r == 0 {
                return Ok(());
            }
            if !self.grow(r) {
                return Err(Refusal::DamagedStore);
            }
        }
    }
    pub(crate) fn merge(&mut self, source: Self) {
        #[cfg(test)]
        self.view.take();
        loop {
            let r = col_boundary::col_jobs_merge(
                &mut self.index,
                &mut self.data,
                &source.index,
                &source.data,
            )
            .unwrap();
            if r == 0 {
                return;
            }
            assert!(self.grow(r));
        }
    }
    pub(super) fn oldest(&self) -> Result<Option<(u64, u32, Job)>, Refusal> {
        let h = &self.index;
        let p = col_boundary::col_jobs_oldest(h).unwrap() as usize;
        if p == 0 {
            return Ok(None);
        }
        let mut job = Job::decode(
            &self.data[h[p + 2] as usize..][..h[p + 3] as usize],
            h[p + 1],
        )?;
        job.pressured = h[p + 4] != 0;
        Ok(Some((h[p + 1], u32::try_from(h[p]).expect("collection ABI range"), job)))
    }
    pub(crate) fn is_empty(&self) -> bool {
        col_boundary::col_jobs_oldest(&self.index).unwrap() == 0
    }
    pub(crate) fn effective(
        &self,
        staged: Option<&Jobs>,
        id: u32,
        prefix: &[u8],
        cut: &[u8],
        before: bool,
        version: u64,
        generation: u64,
        loaded: bool,
    ) -> (u64, bool, bool) {
        let (h, b) = staged.map_or((&[][..], &[][..]), |s| (&s.index[..], &s.data[..]));
        let mut out = [0; 2];
        let found = col_boundary::col_jobs_effective(
            &self.index,
            &self.data,
            h,
            b,
            id,
            prefix,
            cut,
            before,
            version,
            generation,
            loaded,
            &mut out,
        )
        .unwrap();
        (out[0], out[1] != 0, found)
    }
    pub(crate) fn near(
        &self,
        id: u32,
        prefix: &[u8],
        at: &[u8],
        boundary: &[u8],
        forward: bool,
    ) -> Vec<u8> {
        let mut out = [0; 2];
        if col_boundary::col_jobs_near(
            &self.index,
            &self.data,
            id,
            prefix,
            at,
            boundary,
            forward,
            &mut out,
        )
        .unwrap()
        {
            self.data[out[0] as usize..][..out[1] as usize].to_vec()
        } else {
            boundary.to_vec()
        }
    }
}
pub(crate) fn load(
    descriptor: &Descriptor<'_>,
    store: &dyn StoreRead,
) -> Result<Jobs, (CollectionId, Refusal)> {
    let mut jobs = Jobs::default();
    let ids: Vec<_> = descriptor.collections.iter().map(|c| c.id).collect();
    let mut state = [0; 3];
    let mut lo = [0; 7];
    let mut hi = [0; 7];
    let mut failure = 0;
    loop {
        match col_boundary::col_jobs_scan(&ids, &mut state, &mut lo, &mut hi, failure).unwrap() {
            0 => return Ok(jobs),
            1 => (),
            code => return Err((state[1], crate::layout::reason(code as u64))),
        }
        failure = match store.visit(
            Range {
                lo: Bound::Included(&lo),
                hi: Bound::Excluded(&hi),
                limit: usize::MAX,
                reverse: false,
            },
            &mut |key, raw| loop {
                let r = col_boundary::col_jobs_visit(
                    &mut jobs.index,
                    &mut jobs.data,
                    &mut state,
                    key,
                    raw,
                )
                .unwrap();
                if r == 0 {
                    return true;
                }
                if !jobs.grow(r) {
                    return false;
                }
            },
        ) {
            Ok(()) => 0,
            Err(e) => crate::layout::failure(e),
        };
    }
}

// The private abort tests inspect an index by reference.
#[cfg(test)]
impl std::ops::Index<&u32> for Jobs {
    type Output = std::collections::BTreeMap<u64, ()>;
    fn index(&self, id: &u32) -> &Self::Output {
        &self.view.get_or_init(|| {
            let mut result = std::collections::BTreeMap::<u32, Self::Output>::new();
            for row in self.index[2..].chunks_exact(5).take(self.index[0] as usize) {
                result.entry(u32::try_from(row[0]).expect("collection ABI range")).or_default().insert(row[1], ());
            }
            result
        })[id]
    }
}
