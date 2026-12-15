fn at_ci_observation(value:&Option<FileState>)->Vec<u64>{
    let Some(s)=value else{return vec![]};
    #[allow(unused_mut)]
    let mut words=vec![1,s.identity.0,s.identity.1,s.changed.0 as u64,s.changed.1 as u64,
        s.modified.0 as u64,s.modified.1 as u64,s.size,s.link.0,s.link.1,s.link.2 as u64,s.link.3 as u64];
    #[cfg(target_os="linux")]
    if let Some(digest)=s.digest {
        words.extend(digest.chunks_exact(8).map(|bytes|u64::from_le_bytes(bytes.try_into().unwrap())));
    }
    words
}

// K owns the index, append offsets, first-write rule and enumeration.
// The vectors provide storage loans. No borrowed reference spans a growth.
#[derive(Default)]
struct WatchLoans {
    rows: Vec<ci::AtCiWatchRow>,
    names: Vec<u8>,
    words: Vec<u64>,
}

impl WatchLoans {
    fn lookup(&self, path: &Path) -> i64 {
        ci::at_catalogue_lookup(path.as_os_str().as_encoded_bytes(), &self.names, &self.rows).unwrap()
    }

    fn contains_key(&self, path: &Path) -> bool {
        self.lookup(path) > 0
    }

    fn get(&self, path: &Path) -> Option<&[u64]> {
        let at = self.lookup(path);
        if at <= 0 { return None; }
        let row = self.rows[at as usize - 1];
        if row.width == 0 { return None; }
        Some(&self.words[row.offset as usize..][..row.width as usize])
    }

    fn watch(&mut self, path: &Path) -> io::Result<()> {
        let request = self.lookup(path);
        if request > 0 { return Ok(()); }
        let state = at_ci_observation(&file_state(path, None)?);
        let key = path.as_os_str().as_encoded_bytes();
        let old = (self.rows.len(), self.names.len(), self.words.len());
        self.rows.push(Default::default());
        self.names.resize(old.1 + key.len(), 0);
        self.words.resize(old.2 + state.len(), 0);
        match ci::at_catalogue_watch(request, key, &state, &mut self.names, &mut self.words, &mut self.rows) {
            Ok(1) => Ok(()),
            _ => {
                self.rows.truncate(old.0);
                self.names.truncate(old.1);
                self.words.truncate(old.2);
                Err(io::Error::other("invalid catalogue watch request"))
            }
        }
    }

    fn keys(&self, present: bool) -> impl Iterator<Item = &Path> {
        use std::os::unix::ffi::OsStrExt;
        let mut cursor = 0;
        std::iter::from_fn(move || {
            let next = ci::at_catalogue_watch_next(&self.rows, cursor, present).unwrap();
            if next == 0 { return None; }
            cursor = next;
            let row = self.rows[next as usize - 1];
            Some(Path::new(OsStr::from_bytes(&self.names[row.start as usize..row.stop as usize])))
        })
    }
}
