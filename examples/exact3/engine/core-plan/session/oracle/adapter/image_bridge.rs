// The graph provider exposes an ordered map of staged Value loans.
// Only K searches its keys. No candidate payload is copied here.
pub(super) struct Changes<'a> {
    ids: Vec<u64>,
    values: Vec<&'a super::Value>,
}

impl<'a> Changes<'a> {
    pub(super) fn borrow(changes: &'a super::BTreeMap<usize, super::Value>) -> Self {
        let (ids, values) = changes.iter().map(|(&id, value)| (id as u64, value)).unzip();
        Self { ids, values }
    }

    pub(super) fn value(&self, id: usize) -> Option<&'a super::Value> {
        let at = native::ffi::cp_session_image_candidate(id as u64, &self.ids).unwrap();
        #[cfg(test)]
        if std::env::var("CP_IMAGE_FAULT").as_deref() == Ok("candidate") {
            return None;
        }
        self.values.get(at as usize).copied()
    }
}

// K edits the ordered prefix. Scope::reads exposes a mutable BTreeSet
// to the external evaluator, which can replace the whole loan. Import
// it back at the next K edit. Ownership never overlaps.
#[derive(Default)]
pub(super) struct ReadSet {
    words: Vec<u64>,
    external: Option<super::BTreeSet<usize>>,
}

impl ReadSet {
    pub(super) fn loan(&mut self) -> &mut super::BTreeSet<usize> {
        self.external.get_or_insert_with(|| self.words.drain(..).map(|id| id as usize).collect())
    }

    pub(super) fn finish(self) -> super::BTreeSet<usize> {
        self.external.unwrap_or_else(|| self.words.into_iter().map(|id| id as usize).collect())
    }

    fn edit(&mut self, id: usize, flags: u32) -> u32 {
        if let Some(keys) = self.external.take() {
            self.words.extend(keys.into_iter().map(|key| key as u64));
        }
        #[cfg(test)]
        if id == 1 && flags == 4 && std::env::var("CP_IMAGE_FAULT").as_deref() == Ok("skip") {
            return 2;
        }
        let length = self.words.len();
        self.words.push(0);
        let answer = native::ffi::cp_session_image(id as u64, flags, length as u32, &mut self.words).unwrap();
        let count = (answer >> 32) as usize;
        let source = answer as u32;
        assert!(count <= self.words.len() && source != 0 && source != u32::MAX);
        self.words.truncate(count);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K image {id} {flags} {source} {length} {count}");
        }
        #[cfg(test)]
        if source == 4 && std::env::var("CP_IMAGE_FAULT").as_deref() == Ok("reply") {
            return 2;
        }
        source
    }

    pub(super) fn insert(&mut self, id: usize) {
        assert_eq!(self.edit(id, 32), 5);
    }

    pub(super) fn slot(&mut self, id: usize, local: bool, owned: bool, readable: bool,
                        staged: bool, pending: bool) -> u32 {
        let flags = (local as u32) | ((owned as u32) << 1) | ((readable as u32) << 2)
            | ((staged as u32) << 3) | ((pending as u32) << 4);
        self.edit(id, flags)
    }
}
