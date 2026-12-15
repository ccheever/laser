#[derive(Default)]
pub(super) struct WordCache {
    index: Vec<u32>,
    payload: Vec<Vec<u32>>,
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
    pub(super) fn get(&self, key: &WordCacheKey, word: &str) -> Option<&[u32]> {
        let slot = k::ct_get(&self.index, &key.raw(), word.as_bytes()).unwrap();
        self.payload
            .get(slot.checked_sub(1)? as usize)
            .map(Vec::as_slice)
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
        if r == 0 {
            return;
        }
        let entry = pack(
            &entry.glyphs,
            entry.cluster_count.into(),
            &entry.safe_interior_clusters,
        );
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
fn pack(source: &[Glyph], count: u32, ids: &[u16]) -> Vec<u32> {
    let raw: Vec<_> = source
        .iter()
        .flat_map(|g| {
            [
                g.id,
                g.advance.to_bits(),
                g.x_offset.to_bits(),
                g.y_offset.to_bits(),
                g.cluster,
            ]
        })
        .collect();
    let cuts: Vec<u32> = ids.iter().copied().map(u32::from).collect();
    let mut packet =
        vec![0; k::ct_packet_size(raw.len() as u32, cuts.len() as u32, count).unwrap() as usize];
    assert!(k::ct_packet(&raw, &cuts, count, &mut packet).unwrap());
    packet
}
fn emit_packet(
    packet: &[u32],
    base: u32,
    joint: bool,
    glyphs: &mut Vec<Glyph>,
    flags: &mut Vec<u8>,
) -> Option<bool> {
    let size = k::ct_unwrap_size(packet).unwrap();
    if size == u64::MAX {
        return None;
    }
    let start = flags.len();
    flags.resize(start + (size >> 32) as usize, 0);
    let mut raw = vec![0; size as u32 as usize];
    let code = k::ct_emit(
        packet,
        base,
        joint,
        start == 0,
        &mut raw,
        &mut flags[start..],
    )
    .unwrap();
    if code == 0 {
        return None;
    }
    glyphs.extend(raw.chunks_exact(5).map(|x| Glyph {
        id: x[0],
        advance: f32::from_bits(x[1]),
        x_offset: f32::from_bits(x[2]),
        y_offset: f32::from_bits(x[3]),
        cluster: x[4],
    }));
    Some(code == 2)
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
