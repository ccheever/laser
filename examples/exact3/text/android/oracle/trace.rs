// A transparent observer around the stock Shaper and its actual test
// bridges. Store each session separately so interleaved owners can replay.
use exact_layout::{
    FontId, FontMetrics, FontStyle, Lang, Segmentation, ShapeRequest, ShapedRun, Shaper,
    ShaperCapabilities,
};
use exact_text_android::{AndroidShaper, AndroidShaperBridge, HostShapeRequest};
use std::{
    cell::RefCell,
    ops::{Deref, Range},
};
type Event = (Vec<u32>, Vec<u8>, Vec<u8>, Vec<u32>);
struct Capture<B> {
    host: B,
    request: Vec<u32>,
    answer: Vec<u32>,
    keys: Vec<u8>,
}
impl<B> Deref for Capture<B> {
    type Target = B;
    fn deref(&self) -> &B {
        &self.host
    }
}
fn bytes(v: &mut Vec<u32>, s: &str) {
    v.extend(s.bytes().map(u32::from))
}
fn metrics(m: FontMetrics) -> [u32; 7] {
    [
        m.ascent,
        m.descent,
        m.line_gap,
        m.x_height,
        m.alphabetic_baseline,
        m.ideographic_baseline,
        m.hanging_baseline,
    ]
    .map(f32::to_bits)
}
impl<B: AndroidShaperBridge> AndroidShaperBridge for Capture<B> {
    fn shape_run(&mut self, q: &HostShapeRequest<'_>) -> HostShapedRun {
        self.request = vec![
            1,
            0,
            q.context.len() as u32,
            q.target_utf16_start as u32,
            q.target_utf16_len as u32,
            q.weight.into(),
            q.rtl as u32,
            q.face_key.len() as u32,
        ];
        bytes(&mut self.request, q.face_key);
        bytes(&mut self.request, q.lang_tag);
        let run = self.host.shape_run(q);
        for g in &run.glyphs {
            self.answer.extend([
                g.id,
                g.advance.to_bits(),
                g.x_offset.to_bits(),
                g.y_offset.to_bits(),
                g.utf16_index,
                g.face_key.len() as u32,
            ]);
            self.keys.extend(g.face_key.bytes());
        }
        run
    }
    fn font_metrics(&mut self, key: &str, size: f32, w: u16) -> FontMetrics {
        self.request = vec![2, w.into()];
        bytes(&mut self.request, key);
        let m = self.host.font_metrics(key, size, w);
        self.answer.extend(metrics(m));
        m
    }
    fn word_boundaries(&mut self, text: &str, tag: &str) -> Option<Vec<usize>> {
        self.request = vec![3];
        bytes(&mut self.request, tag);
        let r = self.host.word_boundaries(text, tag);
        self.answer.push(r.is_some() as u32);
        if let Some(v) = &r {
            self.answer
                .extend(v.iter().map(|&x| u32::try_from(x).unwrap_or(u32::MAX)))
        }
        r
    }
    fn provider_version(&self) -> String {
        self.host.provider_version()
    }
}
struct Probe<B: AndroidShaperBridge> {
    inner: AndroidShaper<Capture<B>>,
    events: RefCell<Vec<Event>>,
}
impl<B: AndroidShaperBridge> Deref for Probe<B> {
    type Target = AndroidShaper<Capture<B>>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl<B: AndroidShaperBridge> Drop for Probe<B> {
    fn drop(&mut self) {
        println!("start");
        for (v, t, k, r) in self.events.get_mut() {
            println!("[{v:?},{t:?},{k:?},{r:?}]")
        }
    }
}
impl<B: AndroidShaperBridge> Probe<B> {
    fn new(host: B) -> Self {
        Self {
            inner: AndroidShaper::new(Capture {
                host,
                request: vec![],
                answer: vec![],
                keys: vec![],
            }),
            events: RefCell::new(vec![]),
        }
    }
    fn log(&self, v: Vec<u32>, s: &str, r: Vec<u32>) {
        self.events
            .borrow_mut()
            .push((v, s.as_bytes().to_vec(), vec![], r))
    }
    fn tag(&mut self, t: &str) -> Lang {
        let id = self.inner.fonts.lang(t);
        self.log(vec![4], t, vec![id.0]);
        id
    }
    fn reset_session_caches(&mut self) {
        self.inner.reset_session_caches();
        self.log(vec![9], "", vec![1]);
    }
    fn observe(&mut self, mut v: Vec<u32>, text: &str, r: Vec<u32>) {
        let c = &mut self.inner.bridge;
        if !c.request.is_empty() {
            if v[0] == 10 {
                c.request[1] = v[6];
                c.request[2] += v[6];
            }
            self.events.get_mut().push((
                v.clone(),
                text.as_bytes().to_vec(),
                vec![],
                std::mem::take(&mut c.request),
            ));
            v[0] += 1;
            v.append(&mut c.answer);
        }
        self.events
            .get_mut()
            .push((v, text.as_bytes().to_vec(), std::mem::take(&mut c.keys), r));
    }
    fn catalogue(&self) {
        let mut rows = vec![0];
        for (s, w) in self.inner.fonts.faces() {
            rows.extend([s.len() as u32, (*w).into()]);
            bytes(&mut rows, s);
        }
        self.log(vec![7, 0], "", rows);
    }
}
impl<B: AndroidShaperBridge> Shaper for Probe<B> {
    fn shape(&mut self, q: &ShapeRequest<'_>) -> ShapedRun {
        let run = self.inner.shape(q);
        let mut r = vec![0, run.font.0, run.font.size().to_bits()];
        for g in &run.glyphs {
            r.extend([
                g.id,
                g.advance.to_bits(),
                g.x_offset.to_bits(),
                g.y_offset.to_bits(),
                g.cluster,
            ]);
        }
        let idx = |x| u32::try_from(x).unwrap_or(u32::MAX);
        self.observe(
            vec![
                10,
                q.font.0,
                q.font.size().to_bits(),
                q.lang.0,
                q.features.0,
                q.level.0.into(),
                idx(q.context.start),
                idx(q.context.end),
                idx(q.target.start),
                idx(q.target.end),
            ],
            q.paragraph,
            r,
        );
        run
    }
    fn fallback(&mut self, t: &str, s: &FontStyle, l: Lang) -> Vec<(Range<usize>, FontId)> {
        let ranges = self.inner.fallback(t, s, l);
        let mut r = vec![0];
        for (range, id) in &ranges {
            assert_eq!(s.size.to_bits(), id.size().to_bits());
            r.extend([range.start as u32, range.end as u32, id.0]);
        }
        self.observe(
            vec![
                12,
                s.font.0,
                s.size.to_bits(),
                l.0,
                s.features.0,
                s.weight.into(),
            ],
            t,
            r,
        );
        ranges
    }
    fn metrics(&mut self, f: FontId) -> FontMetrics {
        let m = self.inner.metrics(f);
        let mut r = vec![0];
        r.extend(metrics(m));
        self.observe(vec![14, f.0, f.size().to_bits()], "", r);
        m
    }
    fn word_boundaries(&mut self, t: &str, l: Lang) -> Option<Segmentation> {
        let a = self.inner.word_boundaries(t, l);
        let mut r = vec![0];
        if let Some(s) = &a {
            r = vec![4, s.provider.len() as u32];
            bytes(&mut r, &s.provider);
            r.extend(s.boundaries.iter().map(|&x| x as u32));
        }
        self.observe(vec![16, l.0], t, r);
        a
    }
    fn capabilities(&self) -> ShaperCapabilities {
        let c = self.inner.capabilities();
        self.log(
            vec![18],
            "",
            vec![
                c.range_in_context as u32,
                c.unsafe_to_break as u32,
                c.unsafe_to_concat as u32,
            ],
        );
        c
    }
}
