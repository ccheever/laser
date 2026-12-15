#[derive(Default)]
pub struct ExactStateIndex {
    job: [u64; 6],
    heads: Vec<u32>,
    links: Vec<u32>,
    hashes: Vec<u32>,
    store: Vec<(usize, CanonicalState)>,
}

impl ExactStateIndex {
    pub fn lookup_or_insert(&mut self, state: CanonicalState, index: usize) -> Option<usize> {
        loop {
            let saved = self.job[3].checked_sub(1).map(|i| &self.store[i as usize]);
            let (id, digest, bytes): (usize, &[u8], &[u8]) = match saved {
                Some((i, s)) => (*i, &s.digest, &s.bytes),
                None => (0, &[], &[]),
            };
            let op = vfy::vfy_index(
                &mut self.job,
                &mut self.heads,
                &mut self.links,
                &mut self.hashes,
                &state.digest,
                &state.bytes,
                digest,
                bytes,
                id as u64,
            )
            .unwrap();
            match op {
                1 => {
                    let n = (self.heads.len() * 2).max(4);
                    self.heads.resize(n, 0);
                    self.links.resize(n, 0);
                    self.hashes.resize(n, 0);
                    assert!(vfy::vfy_rehash(
                        &mut self.heads,
                        &mut self.links,
                        &self.hashes[..self.store.len()]
                    )
                    .unwrap());
                }
                2 => continue,
                3 => return Some(self.job[5] as usize),
                4 => {
                    self.store.push((index, state));
                    return None;
                }
                _ => panic!("invalid index operation"),
            }
        }
    }

    pub fn merges(&self) -> u64 {
        self.job[1]
    }
    pub fn collisions(&self) -> u64 {
        self.job[2]
    }
}
