fn metadata_words(m: &Metadata) -> [u64; 8] {
    use std::time::UNIX_EPOCH;
    let (sign, delta) = match m.modified() {
        Ok(time) => match time.duration_since(UNIX_EPOCH) {
            Ok(d) => (1, d),
            Err(e) => (2, e.duration()),
        },
        Err(_) => (0, std::time::Duration::ZERO),
    };
    [
        m.dev(),
        m.ino(),
        m.len(),
        sign,
        delta.as_secs(),
        delta.subsec_nanos().into(),
        m.ctime() as u64,
        m.ctime_nsec() as u64,
    ]
}

impl Saved {
    fn matches(&self, path: &Path, key: [u8; 32]) -> bool {
        let check = |saved: &[u64], current: &[u64]| {
            gm_revision::gm_revision(&self.key, &key, self.path == path, saved, current).unwrap()
        };
        match check(&[], &[]) {
            0 => false,
            1 => {
                let current = fs::metadata(path).ok().as_ref().map(metadata_words);
                check(
                    &metadata_words(&self.file),
                    current.as_ref().map_or(&[], |w| w.as_slice()),
                ) == 2
            }
            _ => unreachable!(),
        }
    }
}
