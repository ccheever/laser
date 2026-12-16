// The test overlay supplies the same public DTOs and bridge trait as the pin.
use exact_layout::{
    FontId, FontMetrics, FontStyle, Glyph, Lang, Segmentation, ShapeRequest, ShapedRun, Shaper,
    ShaperCapabilities,
};
use std::{cell::RefCell, ops::Range, rc::Rc};
mod k {
    include!(concat!(env!("TA_ABI"), "/android.rs"));
}
mod owner {
    include!(concat!(env!("TA_ABI"), "/owned.rs"));
}
use owner::host::Session;
include!("boundary.rs");
pub mod jni;
include!("parts.rs");

fn new_session() -> RefCell<Session> {
    let mut session = Session::new(1).unwrap();
    session.create(0).unwrap();
    RefCell::new(session)
}
// Each local index is relative to a bounded loan. Wide positions use
// the page methods and retain their original u64 offset.
fn index(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
fn string(bytes: &[u32]) -> String {
    String::from_utf8(bytes.iter().map(|x| u8::try_from(*x).unwrap()).collect()).unwrap()
}
pub struct Utf16Map(RefCell<Session>, Vec<MapPage>);
impl Default for Utf16Map {
    fn default() -> Self {
        Self(new_session(), vec![])
    }
}
impl Utf16Map {
    pub fn fill(&mut self, text: &str) {
        if text.len() > PAGE {
            return self.fill_pages(text);
        }
        self.1.clear();
        assert!(self.0.get_mut().fill(0, text.as_bytes()).unwrap())
    }
    fn at(&self, kind: u32, i: usize) -> usize {
        if !self.1.is_empty() {
            return self.page_offset(kind, i);
        }
        self.0.borrow_mut().offset(0, kind, index(i)).unwrap() as usize
    }
    pub fn unit_len(&self) -> usize {
        self.at(0, 0)
    }
    pub fn unit(&self, i: usize) -> usize {
        self.at(1, i)
    }
    pub fn byte(&self, i: usize) -> usize {
        self.at(2, i)
    }
}
pub fn monotone_clusters(glyphs: &mut [Glyph], rtl: bool) {
    let mut column: Vec<_> = glyphs.iter().map(|g| g.cluster).collect();
    assert_eq!(
        k::ta_monotone(&mut column, rtl).unwrap() as usize,
        glyphs.len()
    );
    for (g, c) in glyphs.iter_mut().zip(column) {
        g.cluster = c
    }
}
pub fn decode_packed_run(bytes: &[u8]) -> Option<HostShapedRun> {
    let n = k::ta_wire(bytes, &mut []).unwrap();
    if n == 0 {
        return None;
    }
    let mut data = vec![0; n as usize];
    assert_eq!(k::ta_wire(bytes, &mut data).unwrap(), n);
    Some(project_run(bytes, &data))
}
fn project_run(bytes: &[u8], data: &[u32]) -> HostShapedRun {
    HostShapedRun {
        total_advance: f32::from_bits(data[0]),
        glyphs: data[1..]
            .chunks_exact(7)
            .map(|r| {
                let p = r[1] as usize;
                HostGlyph {
                    id: r[0],
                    face_key: String::from_utf8(bytes[p..p + r[2] as usize].to_vec()).unwrap(),
                    advance: f32::from_bits(r[3]),
                    x_offset: f32::from_bits(r[4]),
                    y_offset: f32::from_bits(r[5]),
                    utf16_index: r[6],
                }
            })
            .collect(),
    }
}

pub struct AndroidFonts {
    session: Rc<RefCell<Session>>,
    // Read-only projections for methods returning references into self.
    faces: Vec<(String, u16)>,
    langs: Vec<String>,
    fields: Fields,
}
impl Default for AndroidFonts {
    fn default() -> Self {
        Self::new()
    }
}
impl AndroidFonts {
    fn step(&self, v: &[u32], text: &str, keys: &[u8]) -> Vec<u32> {
        Self::invoke(&self.session, v, text, keys)
    }
    fn invoke(state: &RefCell<Session>, v: &[u32], text: &str, keys: &[u8]) -> Vec<u32> {
        let mut s = state.borrow_mut();
        let n = s.step(0, v, text.as_bytes(), keys).unwrap();
        assert_ne!(n, 0, "K refused request {}", v[0]);
        let mut r = vec![0; n as usize];
        assert!(s.read(0, &mut r).unwrap());
        r
    }
    fn sync(&mut self) {
        let data = self.step(&[7, index(self.faces.len())], "", &[]);
        let mut rest = &data[1..];
        while !rest.is_empty() {
            let end = 2 + rest[0] as usize;
            self.faces.push((
                self.fields.project(&rest[2..end]),
                u16::try_from(rest[1]).unwrap(),
            ));
            rest = &rest[end..];
        }
    }
    pub fn new() -> Self {
        let mut f = Self {
            session: Rc::new(new_session()),
            faces: vec![],
            langs: vec![String::new()],
            fields: Fields::default(),
        };
        f.step(&[0], "", &[]);
        f.sync();
        f
    }
    pub fn intern(&mut self, key: &str, w: u16) -> u32 {
        let token = self.fields.token(key);
        let id = self.step(&[1, w.into()], &token, &[])[0];
        self.sync();
        id
    }
    pub fn register_custom_stack(&mut self, stack: u16, members: Vec<String>) {
        if members.iter().map(String::len).sum::<usize>() + members.len() + 24 > PAGE
            || members.first().is_some_and(|m| m.starts_with('\0'))
        {
            return self.register_pages(stack, members);
        }
        if let Some(old) = self.fields.stems.get_mut(stack as usize) {
            *old = None
        }
        let mut v = vec![3, stack.into()];
        v.extend(members.iter().map(|s| s.len() as u32));
        self.step(&v, &members.concat(), &[]);
    }
    pub fn resolve_font(&mut self, base: FontId, size: f32, weight: u16) -> FontId {
        self.prepare(base.0, weight.into());
        let r = self.step(&[2, base.0, size.to_bits(), weight.into()], "", &[]);
        self.sync();
        FontId(r[0]).at_size(f32::from_bits(r[1]))
    }
    pub fn face_key(&self, id: FontId) -> (&str, u16) {
        let i = self.step(&[5, id.0], "", &[])[0];
        let f = &self.faces[i as usize];
        (&f.0, f.1)
    }
    pub fn faces(&self) -> &[(String, u16)] {
        let count = self.step(&[7, u32::MAX], "", &[])[0];
        &self.faces[..count as usize]
    }
    pub fn lang(&mut self, tag: &str) -> Lang {
        let token = self.fields.token(tag);
        let id = self.step(&[4], &token, &[])[0];
        if id as usize == self.langs.len() {
            self.langs.push(tag.into())
        }
        Lang(id)
    }
    pub fn lang_tag(&self, lang: Lang) -> &str {
        let id = self.step(&[6, lang.0], "", &[])[0];
        &self.langs[id as usize]
    }
    pub fn clear_environment_caches(&mut self) {
        self.step(&[8], "", &[]);
    }
}

pub struct AndroidShaper<B: AndroidShaperBridge> {
    pub bridge: B,
    pub fonts: AndroidFonts,
    runs: Rc<RefCell<Session>>,
}
impl<B: AndroidShaperBridge> AndroidShaper<B> {
    pub fn new(bridge: B) -> Self {
        let fonts = AndroidFonts::new();
        Self {
            bridge,
            runs: Rc::clone(&fonts.session),
            fonts,
        }
    }
    pub fn reset_session_caches(&mut self) {
        self.bind();
        self.fonts.step(&[9], "", &[]);
    }
    // Normally both handles point to one owner. On a user-initiated
    // exchange leave both originals intact for the other shaper.
    fn bind(&mut self) {
        if Rc::ptr_eq(&self.runs, &self.fonts.session) {
            return;
        }
        let mut next = new_session();
        Self::transfer(&mut self.runs.borrow_mut(), next.get_mut(), true);
        Self::transfer(&mut self.fonts.session.borrow_mut(), next.get_mut(), false);
        self.runs = Rc::new(next);
        self.fonts.session = Rc::clone(&self.runs);
    }
    fn transfer(src: &mut Session, dst: &mut Session, runs: bool) {
        let n = src.catalogue(0, runs).unwrap();
        let mut data = vec![0; n as usize];
        assert!(src.read(0, &mut data).unwrap());
        assert!(dst.attach(0, runs, &data).unwrap());
    }
    fn callback<T>(&mut self, body: impl FnOnce(&mut B) -> T) -> T {
        use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
        match catch_unwind(AssertUnwindSafe(|| body(&mut self.bridge))) {
            Ok(value) => value,
            Err(payload) => {
                // The stock caller can catch this panic and reuse the shaper.
                // Cancel the outstanding request, then refresh the borrowed
                // catalogue view, including faces resolved before calling out.
                assert!(self.fonts.session.borrow_mut().cancel(0).unwrap());
                self.fonts.sync();
                resume_unwind(payload)
            }
        }
    }
    fn run(&mut self, mut v: Vec<u32>, text: &str) -> Vec<u32> {
        self.bind();
        self.fonts
            .prepare(v[1], if v[0] == 12 { v[5] } else { 400 });
        let mut r = self.fonts.step(&v, text, &[]);
        if r[0] == 1 {
            let end = 8 + r[7] as usize;
            let face = self.fonts.fields.project(&r[8..end]);
            let lang = self.fonts.fields.project(&r[end..]);
            let host = self.callback(|bridge| {
                bridge.shape_run(&HostShapeRequest {
                    context: &text[r[1] as usize..r[2] as usize],
                    target_utf16_start: r[3] as usize,
                    target_utf16_len: r[4] as usize,
                    weight: u16::try_from(r[5]).unwrap(),
                    rtl: r[6] != 0,
                    size: f32::from_bits(v[2]),
                    face_key: &face,
                    lang_tag: &lang,
                })
            });
            let mut keys = vec![];
            v[0] += 1;
            for g in host.glyphs {
                let key = self.fonts.fields.token(&g.face_key);
                v.extend([
                    g.id,
                    g.advance.to_bits(),
                    g.x_offset.to_bits(),
                    g.y_offset.to_bits(),
                    g.utf16_index,
                    key.len() as u32,
                ]);
                keys.extend_from_slice(key.as_bytes());
            }
            r = self.fonts.step(&v, text, &keys);
        }
        self.fonts.sync();
        r
    }
}
impl<B: AndroidShaperBridge> Shaper for AndroidShaper<B> {
    fn shape(&mut self, q: &ShapeRequest<'_>) -> ShapedRun {
        let v = vec![
            10,
            q.font.0,
            q.font.size().to_bits(),
            q.lang.0,
            q.features.0,
            q.level.0.into(),
            index(q.context.start),
            index(q.context.end),
            index(q.target.start),
            index(q.target.end),
        ];
        let r = if q.paragraph.len() > PAGE {
            self.shape_parts(q, v)
        } else {
            self.run(v, q.paragraph)
        };
        let glyphs = r[3..]
            .chunks_exact(5)
            .map(|g| Glyph {
                id: g[0],
                advance: f32::from_bits(g[1]),
                x_offset: f32::from_bits(g[2]),
                y_offset: f32::from_bits(g[3]),
                cluster: g[4],
            })
            .collect();
        ShapedRun {
            glyphs,
            font: FontId(r[1]).at_size(f32::from_bits(r[2])),
            unsafe_to_break: None,
            unsafe_to_concat: None,
        }
    }
    fn fallback(&mut self, text: &str, s: &FontStyle, lang: Lang) -> Vec<(Range<usize>, FontId)> {
        if text.len() > PAGE {
            return self.fallback_parts(text, s, lang);
        }
        let r = self.run(
            vec![
                12,
                s.font.0,
                s.size.to_bits(),
                lang.0,
                s.features.0,
                s.weight.into(),
            ],
            text,
        );
        r[1..]
            .chunks_exact(3)
            .map(|g| (g[0] as usize..g[1] as usize, FontId(g[2]).at_size(s.size)))
            .collect()
    }
    fn metrics(&mut self, font: FontId) -> FontMetrics {
        self.fonts.prepare(font.0, 400);
        let mut v = vec![14, font.0, font.size().to_bits()];
        let mut r = self.fonts.step(&v, "", &[]);
        if r[0] == 2 {
            let face = self.fonts.fields.project(&r[2..]);
            let m = self.callback(|bridge| {
                bridge.font_metrics(&face, font.size(), u16::try_from(r[1]).unwrap())
            });
            v[0] = 15;
            v.extend(
                [
                    m.ascent,
                    m.descent,
                    m.line_gap,
                    m.x_height,
                    m.alphabetic_baseline,
                    m.ideographic_baseline,
                    m.hanging_baseline,
                ]
                .map(f32::to_bits),
            );
            r = self.fonts.step(&v, "", &[]);
        }
        self.fonts.sync();
        let f = |i: usize| f32::from_bits(r[i]);
        FontMetrics {
            ascent: f(1),
            descent: f(2),
            line_gap: f(3),
            x_height: f(4),
            alphabetic_baseline: f(5),
            ideographic_baseline: f(6),
            hanging_baseline: f(7),
        }
    }
    fn word_boundaries(&mut self, text: &str, lang: Lang) -> Option<Segmentation> {
        let loan = if text.len() > PAGE { "" } else { text };
        let q = self.fonts.step(&[16, lang.0], loan, &[]);
        let tag = self.fonts.fields.project(&q[1..]);
        let ans = self.callback(|bridge| bridge.word_boundaries(text, &tag));
        let mut v = vec![17, lang.0, ans.is_some() as u32];
        let wide = if text.len() > PAGE {
            ans.map(|positions| self.fonts.marks(text, &positions))
        } else {
            v.extend(ans.into_iter().flatten().map(index));
            None
        };
        let r = self.fonts.step(&v, loan, &[]);
        if r[0] == 0 {
            return None;
        }
        let end = 2 + r[1] as usize;
        Some(Segmentation {
            boundaries: wide.unwrap_or_else(|| r[end..].iter().map(|&i| i as usize).collect()),
            provider: string(&r[2..end]),
            version: self.bridge.provider_version(),
        })
    }
    fn capabilities(&self) -> ShaperCapabilities {
        let r = self.fonts.step(&[18], "", &[]);
        ShaperCapabilities {
            range_in_context: r[0] != 0,
            unsafe_to_break: r[1] != 0,
            unsafe_to_concat: r[2] != 0,
        }
    }
}
