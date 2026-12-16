fn call(v: &[u32], text: &str) -> [u32; 16] {
    let mut dst = [0; 16];
    let n = text_k::la_text_call(v, text.as_bytes(), &mut dst, &mut []).unwrap();
    assert!(n > 0);
    dst
}
fn font_cmd(index: u32, italic: bool) -> [u32; 16] {
    call(&[1, index, italic as u32], "")
}
use core::cell::{OnceCell, RefCell};
use text_k::owned::host::Session;

struct ParagraphBytes {
    store: RefCell<Session>,
    // Only Deref/AsRef need a borrow that outlives the K call.
    view: OnceCell<String>,
}
impl ParagraphBytes {
    fn new() -> Self {
        let mut store = Session::new(1).unwrap();
        store.create(0).unwrap();
        Self {
            store: RefCell::new(store),
            view: OnceCell::new(),
        }
    }

    fn text(&self) -> &str {
        self.view.get_or_init(|| {
            let mut store = self.store.borrow_mut();
            let n = store.copy(0, 0, &mut []).unwrap();
            let mut data = vec![0; n as usize];
            for (i, dst) in data.chunks_mut(LOAN).enumerate() {
                assert_eq!(
                    store.copy(0, (i * LOAN).try_into().unwrap(), dst).unwrap(),
                    n
                );
            }
            String::from_utf8(data).unwrap()
        })
    }
}

const LOAN: usize = 1 << 20;
fn reserve_paragraph(n: usize, default: bool) -> ShapeParagraph {
    let count = text_k::la_text_defaults(9, n.try_into().unwrap(), default.into()).unwrap();
    let capacity = count.checked_sub(1).expect("paragraph exceeds K capacity");
    let bytes = ParagraphBytes::new();
    if capacity != 0 {
        bytes
            .view
            .set(String::with_capacity(capacity.try_into().unwrap()))
            .unwrap();
    }
    ShapeParagraph(alloc::rc::Rc::new(bytes))
}

fn paragraph(text: &str) -> ShapeParagraph {
    index(text.len());
    let mut bytes = ParagraphBytes::new();
    let mut src = text.as_bytes();
    loop {
        let n = bytes
            .store
            .get_mut()
            .load(0, &src[..src.len().min(LOAN + 1)], LOAN as _)
            .unwrap() as usize;
        assert!(n > 0 || src.is_empty());
        src = &src[n..];
        if src.is_empty() {
            break;
        }
    }
    ShapeParagraph(alloc::rc::Rc::new(bytes))
}
fn paragraph_view(p: &ShapeParagraph, op: u32) -> &str {
    let text = p.0.text();
    let n = text_k::la_text_defaults(op, index(text.len()).into(), 0).unwrap();
    &text[..usize::try_from(n).unwrap()]
}
fn fits(r: &ShapeRequest<'_>) -> bool {
    [
        r.target.start,
        r.target.end,
        r.context.start,
        r.context.end,
        r.paragraph.len(),
    ]
    .into_iter()
    .all(|n| text_k::la_text_defaults(15, n.try_into().unwrap(), 0).unwrap() != 0)
}
fn index(n: usize) -> u32 {
    assert_ne!(
        text_k::la_text_defaults(15, n.try_into().unwrap(), 0).unwrap(),
        0,
        "index exceeds K range"
    );
    n.try_into().unwrap()
}
fn request_view(i: &ShapeInput) -> ShapeRequest<'_> {
    let mut ranges = [0; 4];
    let bounds = [i.target.start, i.target.end, i.context.start, i.context.end]
        .map(|x| u64::try_from(x).unwrap());
    assert_eq!(
        text_k::la_text_wide_request(1, &bounds, &mut ranges, &[], &[]).unwrap(),
        1
    );
    let [a, b, c, d] = ranges.map(|x| usize::try_from(x).unwrap());
    let target = a..b;
    let context = c..d;
    let d = call(
        &[
            13,
            0,
            0,
            0,
            0,
            i.font.0,
            i.font.1,
            i.features.0,
            i.level.0.into(),
            i.script.0,
            i.lang.0,
            0,
            0,
        ],
        &i.paragraph,
    );
    ShapeRequest {
        paragraph: &i.paragraph[d[11] as usize..][..d[12] as usize],
        shared: (d[10] != 0).then_some(&i.paragraph),
        target,
        context,
        font: FontInstance(d[4], d[5]),
        features: FeatureSetId(d[6]),
        level: BidiLevel(d[7].try_into().unwrap()),
        script: Script(d[8]),
        lang: Lang(d[9]),
    }
}
fn bounds(r: &ShapeRequest<'_>) -> [u64; 4] {
    [r.target.start, r.target.end, r.context.start, r.context.end]
        .map(|x| u64::try_from(x).unwrap())
}
fn accepted(r: &ShapeRequest<'_>, glyph: &Glyph, previous: Option<u32>) -> bool {
    let mut args = metadata(r, 0).to_vec();
    args.extend([previous.is_some() as _, previous.unwrap_or(0)]);
    args.extend(glyph_words(glyph));
    text_k::la_text_wide_request(2, &bounds(r), &mut [], &args, r.paragraph.as_bytes()).unwrap()
        != 0
}
fn metadata(r: &ShapeRequest<'_>, revision: u64) -> [u32; 12] {
    [
        0,
        0,
        0,
        0,
        r.font.0,
        r.font.1,
        r.features.0,
        r.level.0.into(),
        r.script.0,
        r.lang.0,
        revision as _,
        (revision >> 32) as _,
    ]
}
fn encode(op: u32, r: &ShapeRequest<'_>) -> Vec<u32> {
    let mut v = vec![op];
    let mut fields = metadata(r, 0);
    if op != 14 {
        for (word, n) in fields.iter_mut().zip(bounds(r)) {
            *word = n.try_into().expect("invalid shaping bounds");
        }
    }
    v.extend(fields);
    v
}
fn glyph_words(g: &Glyph) -> [u32; 5] {
    [
        g.id,
        g.advance.to_bits(),
        g.x_offset.to_bits(),
        g.y_offset.to_bits(),
        g.cluster,
    ]
}
fn compare(a: &ShapeInput, b: &ShapeInput, op: u32) -> core::cmp::Ordering {
    let mut v = vec![op];
    let (x, y) = (a.request(), b.request());
    let mut both = bounds(&x).to_vec();
    both.extend(bounds(&y));
    let order = text_k::la_text_wide_request(0, &both, &mut [], &[], &[]).unwrap();
    if order != 0 {
        return order.cmp(&0);
    }
    v.extend(metadata(&x, a.metric_revision));
    v.extend(metadata(&y, b.metric_revision));
    text_k::la_text_pair(
        op,
        &v[1..],
        a.paragraph.as_bytes(),
        b.paragraph.as_bytes(),
        a.paragraph.hash(),
        b.paragraph.hash(),
        false,
    )
    .unwrap()
    .cmp(&0)
}
const WINDOW: usize = 16384;

fn debug_paragraph(p: &ShapeParagraph, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    let mut bytes = p.as_bytes();
    let mut first = true;
    let mut dst = vec![0; bytes.len().min(WINDOW) * 10 + 2];
    loop {
        // One lookahead byte lets K distinguish a full scalar from a split.
        let loan = &bytes[..bytes.len().min(WINDOW + 1)];
        let mut span = [0; 2];
        let n = text_k::la_text_call(&[12, WINDOW as _, first as _], loan, &mut span, &mut dst)
            .unwrap();
        assert_ne!(n, 0);
        f.write_str(core::str::from_utf8(&dst[span[1] as usize..n as usize]).unwrap())?;
        bytes = &bytes[span[0] as usize..];
        if bytes.is_empty() {
            return Ok(());
        }
        assert_ne!(span[0], 0);
        first = false;
    }
}

fn accepts_run(r: &ShapeRequest<'_>, run: &ShapedRun) -> bool {
    let mut v = encode(6, r);
    v.extend([run.font.0, run.font.1]);
    let mut start = 0;
    loop {
        let end = run.glyphs.len().min(start + WINDOW);
        v.truncate(15);
        for g in &run.glyphs[start..end] {
            v.extend(glyph_words(g));
        }
        if call(&v, r.paragraph)[0] == 0 {
            return false;
        }
        if end == run.glyphs.len() {
            return true;
        }
        // Keep the preceding cluster for K's cross-window ordering check.
        start = end - 1;
    }
}

fn shape_run(em: f32, r: &ShapeRequest<'_>) -> ShapedRun {
    let mut v = encode(8, r);
    v.extend([em.to_bits(), WINDOW as u32]);
    let bytes = r
        .target
        .end
        .saturating_sub(r.target.start)
        .min(r.paragraph.len())
        .min(WINDOW);
    let next = bytes * 5 + 3;
    let mut words = vec![0; next + 2];
    let mut flags = vec![0; bytes * 2];
    let mut glyphs = Vec::new();
    let mut breaks = Vec::new();
    let mut concat = Vec::new();
    loop {
        let n = text_k::la_text_call(&v, r.paragraph.as_bytes(), &mut words, &mut flags).unwrap()
            as usize;
        assert!(n >= 3, "invalid shaping bounds");
        glyphs.extend(words[3..n].chunks_exact(5).map(|w| Glyph {
            id: w[0],
            advance: f32::from_bits(w[1]),
            x_offset: f32::from_bits(w[2]),
            y_offset: f32::from_bits(w[3]),
            cluster: w[4],
        }));
        let count = words[2] as usize;
        breaks.extend(flags[..count].iter().map(|b| *b != 0));
        concat.extend(flags[count..2 * count].iter().map(|b| *b != 0));
        v[1..3].copy_from_slice(&words[next..]);
        if v[1] == v[2] {
            break;
        }
        assert_ne!(count, 0);
    }
    ShapedRun {
        glyphs: glyphs.into(),
        font: FontInstance(words[0], words[1]),
        unsafe_to_break: Some(breaks),
        unsafe_to_concat: Some(concat),
    }
}
fn metrics_for(em: f32) -> FontMetrics {
    let d = call(&[3, em.to_bits(), 0], "").map(f32::from_bits);
    FontMetrics {
        ascent: d[0],
        descent: d[1],
        line_gap: d[2],
        x_height: d[3],
        alphabetic_baseline: d[4],
        ideographic_baseline: d[5],
        hanging_baseline: d[6],
    }
}

fn append(p: &mut ShapeParagraph, ch: char) {
    if text_k::la_text_defaults(16, alloc::rc::Rc::strong_count(&p.0) as u64, 0).unwrap() != 0 {
        *p = paragraph(p.as_str());
    }
    let bytes = alloc::rc::Rc::get_mut(&mut p.0).unwrap();
    let mut suffix = [0; 4];
    let n = bytes
        .store
        .get_mut()
        .append(0, ch.into(), &mut suffix)
        .unwrap();
    assert_ne!(n, 0);
    if let Some(view) = bytes.view.get_mut() {
        view.push_str(core::str::from_utf8(&suffix[..n as usize]).unwrap());
    }
}
