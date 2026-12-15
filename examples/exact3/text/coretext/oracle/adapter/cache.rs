#[derive(Default)]
pub(super) struct WordCache {
    index: Vec<u32>,
    payload: Vec<CachedWord>,
}
impl WordCacheKey {
    fn raw(&self) -> [u32; 5] {
        [
            self.font.0,
            self.font.size().to_bits(),
            self.lang.0,
            self.level.0.into(),
            self.features.0,
        ]
    }
}
impl WordCache {
    pub(super) fn has_bucket(&self, key: &WordCacheKey) -> bool {
        k::ct_bucket(&self.index, &key.raw()).unwrap()
    }
    pub(super) fn get(&self, key: &WordCacheKey, word: &str) -> Option<&CachedWord> {
        let slot = k::ct_get(&self.index, &key.raw(), word.as_bytes()).unwrap();
        self.payload.get(slot.checked_sub(1)? as usize)
    }
    pub(super) fn len(&self) -> usize {
        k::ct_cache_len(&self.index).unwrap() as usize
    }
    pub(super) fn clear(&mut self) {
        k::ct_clear(&mut self.index).unwrap();
        self.payload.clear();
    }
    pub(super) fn insert(&mut self, key: WordCacheKey, word: &str, entry: CachedWord) {
        let n = k::ct_cache_need(&self.index).unwrap() as usize;
        if n > self.index.len() {
            self.index.resize(n, 0);
        }
        let r = k::ct_insert(
            &mut self.index,
            &key.raw(),
            word.as_bytes(),
            entry.concat_safe,
        )
        .unwrap();
        match r >> 32 {
            0 => (),
            1 => self.payload.push(entry),
            2 => self.payload[r as u32 as usize - 1] = entry,
            3 => {
                self.payload.clear();
                self.payload.push(entry);
            }
            _ => panic!("word cache loan rejected"),
        }
        assert_eq!(self.len(), self.payload.len());
    }
}
pub(super) fn count_clusters(g: &[Glyph]) -> usize {
    let a: Vec<_> = g.iter().map(|g| g.cluster).collect();
    k::ct_count_clusters(&a).unwrap() as usize
}
pub(super) fn extract_safe_interior(bits: Option<&[bool]>) -> Box<[u16]> {
    let a: Vec<_> = bits
        .unwrap_or_default()
        .iter()
        .map(|&x| u8::from(x))
        .collect();
    let mut ids = vec![0; a.len()];
    let n = k::ct_interior(&a, &mut ids).unwrap() as usize;
    ids[..n].iter().map(|&x| x as u16).collect()
}
pub(super) fn single_word_safety(word: &CachedWord) -> Option<Vec<bool>> {
    let ids: Vec<_> = word
        .safe_interior_clusters
        .iter()
        .copied()
        .map(u32::from)
        .collect();
    let mut bits = vec![0; word.cluster_count as usize];
    k::ct_safety(&ids, &mut bits)
        .unwrap()
        .then(|| bits.into_iter().map(|x| x != 0).collect())
}
pub(super) fn rebased(source: &[Glyph], base: u32, relative: bool) -> Vec<Glyph> {
    let mut clusters: Vec<_> = source.iter().map(|g| g.cluster).collect();
    assert!(k::ct_rebase(&mut clusters, base, relative).unwrap());
    source
        .iter()
        .copied()
        .zip(clusters)
        .map(|(mut g, c)| {
            g.cluster = c;
            g
        })
        .collect()
}
