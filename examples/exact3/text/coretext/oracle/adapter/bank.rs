// The generated owner supplies allocation, lifetime, indexing and eviction.
// Rust borrows its output buffers for one call, then converts to public types.
use super::k::host::Session;
use super::slots::Key;
use exact_layout::{FontId, Glyph, ShapedRun};
use std::cell::RefCell;

pub(crate) struct Bank(pub(crate) RefCell<Session>);
impl Default for Bank {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(RefCell::new(session))
    }
}
impl Bank {
    pub(crate) fn clear(&mut self) {
        assert!(self.0.get_mut().ct_reset_bank(0).unwrap());
    }
    pub(crate) fn put(&mut self, key: impl Key, words: &[u32]) {
        let [a, b, c] = key.raw_key();
        assert!(self.0.get_mut().ct_put(0, a, b, c, false, words).unwrap());
    }
    pub(crate) fn read(&self, key: &impl Key, cluster: Option<u32>) -> Option<Vec<u32>> {
        let [a, b, c] = key.raw_key();
        let mut s = self.0.borrow_mut();
        let mut read = |dst: &mut [u32]| {
            s.ct_read(0, a, b, c, cluster.is_some(), cluster.unwrap_or(0), dst)
                .unwrap()
        };
        let n = read(&mut []);
        if n == u32::MAX {
            return None;
        }
        let mut out = vec![0; n as usize];
        assert_eq!(read(&mut out), n);
        Some(out)
    }
    pub(crate) fn face(&self, key: &impl Key) -> Option<Option<FontId>> {
        let v = self.read(key, None)?;
        Some((v[0] != 0).then(|| FontId(v[1]).at_size(f32::from_bits(v[2]))))
    }
    pub(crate) fn learn(&mut self, key: impl Key, font: Option<FontId>) {
        self.put(key, &font.map_or([0; 3], |f| [1, f.0, f.size().to_bits()]));
    }
    pub(crate) fn scalar(&self, key: &impl Key, cluster: u32) -> Option<ShapedRun> {
        let v = self.read(key, Some(cluster))?;
        let end = 4 + 5 * v[0] as usize;
        let bits = (v[3] != 0).then(|| v[end..].iter().map(|x| *x != 0).collect::<Vec<_>>());
        Some(ShapedRun {
            glyphs: decode(&v[4..end]),
            font: FontId(v[1]).at_size(f32::from_bits(v[2])),
            unsafe_to_break: bits.clone(),
            unsafe_to_concat: bits,
        })
    }
    pub(crate) fn save_scalar(&mut self, key: impl Key, run: &ShapedRun) {
        let [a, b, c] = key.raw_key();
        let mut v = vec![
            run.glyphs.len() as u32,
            run.font.0,
            run.font.size().to_bits(),
            run.unsafe_to_break.is_some() as u32,
        ];
        encode(&mut v, &run.glyphs);
        v.extend(run.unsafe_to_break.iter().flatten().map(|x| u32::from(*x)));
        assert!(self.0.get_mut().ct_put(0, a, b, c, true, &v).unwrap());
    }
    pub(crate) fn len(&self) -> usize {
        self.0.borrow_mut().ct_recent(0).unwrap() as usize
    }
}
fn encode(raw: &mut Vec<u32>, glyphs: &[Glyph]) {
    raw.extend(glyphs.iter().flat_map(|g| {
        [
            g.id,
            g.advance.to_bits(),
            g.x_offset.to_bits(),
            g.y_offset.to_bits(),
            g.cluster,
        ]
    }));
}
pub(crate) fn decode(raw: &[u32]) -> Box<[Glyph]> {
    raw.chunks_exact(5)
        .map(|g| Glyph {
            id: g[0],
            advance: f32::from_bits(g[1]),
            x_offset: f32::from_bits(g[2]),
            y_offset: f32::from_bits(g[3]),
            cluster: g[4],
        })
        .collect()
}
#[derive(Default)]
pub(crate) struct WindowInput {
    rows: Vec<u32>,
    raw: Vec<u32>,
}
impl WindowInput {
    pub(crate) fn append(
        &mut self,
        bytes: std::ops::Range<usize>,
        font: FontId,
        rtl: bool,
        clean: bool,
        glyphs: &[Glyph],
    ) {
        self.rows.extend([
            bytes.start as u32,
            bytes.end as u32,
            font.0,
            font.size().to_bits(),
            rtl as u32,
            clean as u32,
            (self.raw.len() / 5) as u32,
            glyphs.len() as u32,
        ]);
        encode(&mut self.raw, glyphs);
    }
    pub(crate) fn send(
        self,
        bank: &mut Bank,
        text: &str,
        lang: exact_layout::Lang,
        features: exact_layout::FeatureSetId,
    ) {
        assert!(bank
            .0
            .get_mut()
            .ct_save_window(
                0,
                text.as_bytes(),
                lang.0,
                features.0,
                &self.rows,
                &self.raw
            )
            .unwrap());
    }
}

impl Bank {
    pub(crate) fn name(&mut self, name: &str, create: bool) -> u32 {
        let id = self
            .0
            .get_mut()
            .ct_name_id(0, name.as_bytes(), create)
            .unwrap();
        assert!(!create || id != 0);
        id
    }
    pub(crate) fn put_string(&mut self, key: (u32, u32), s: &str) {
        self.put(key, &s.bytes().map(u32::from).collect::<Vec<_>>());
    }
    pub(crate) fn string(&self, key: (u32, u32)) -> String {
        String::from_utf8(
            self.read(&key, None)
                .unwrap()
                .into_iter()
                .map(|v| v as u8)
                .collect(),
        )
        .unwrap()
    }
}
