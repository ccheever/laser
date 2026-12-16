fn call(v: &[u32], text: &str) -> [u32; 16] {
    let mut dst = [0; 16];
    let n = text_k::la_text_call(v, text.as_bytes(), &mut dst, &mut []).unwrap();
    assert!(n > 0);
    dst
}
fn font_cmd(index: u32, italic: bool) -> [u32; 16] {
    call(&[1, index, italic as u32], "")
}
use core::cell::RefCell;
use text_k::owned::host::Session;

struct ParagraphBytes {
    pages: RefCell<Vec<Session>>,
    // Stable UTF-8 loan for as_str, AsRef and Deref. The owner returns
    // the initial bytes and each appended suffix.
    view: String,
}
impl ParagraphBytes {
    fn new(view: String) -> Self {
        let mut store = Session::new(1).unwrap();
        store.create(0).unwrap();
        Self {
            pages: RefCell::new(vec![store]),
            view,
        }
    }
}

const LOAN: usize = 1 << 20;
fn reserve_paragraph(n: usize, default: bool) -> ShapeParagraph {
    let count = text_k::la_text_defaults(9, n.try_into().unwrap(), default.into()).unwrap();
    let capacity = count.checked_sub(1).expect("paragraph exceeds K capacity");
    let bytes = ParagraphBytes::new(String::with_capacity(capacity.try_into().unwrap()));
    ShapeParagraph(alloc::rc::Rc::new(bytes))
}

fn paragraph(text: &str) -> ShapeParagraph {
    let mut bytes = ParagraphBytes::new(String::new());
    load_bytes(bytes.pages.get_mut(), text.as_bytes());
    finish_paragraph(bytes, vec![0; text.len()])
}
fn paragraph_owned(text: String) -> ShapeParagraph {
    let mut bytes = ParagraphBytes::new(String::new());
    load_bytes(bytes.pages.get_mut(), text.as_bytes());
    finish_paragraph(bytes, text.into_bytes())
}
fn finish_paragraph(mut bytes: ParagraphBytes, mut data: Vec<u8>) -> ShapeParagraph {
    copy_view(&mut bytes, &mut data);
    bytes.view = String::from_utf8(data).unwrap();
    ShapeParagraph(alloc::rc::Rc::new(bytes))
}

fn next_page(pages: &mut Vec<Session>) {
    let digest = pages.last_mut().unwrap().hash(0).unwrap();
    let mut store = Session::new(1).unwrap();
    store.create(0).unwrap();
    assert!(store.resume(0, digest).unwrap());
    pages.push(store);
}

fn load_bytes(pages: &mut Vec<Session>, mut src: &[u8]) {
    loop {
        let n = pages
            .last_mut()
            .unwrap()
            .load(0, &src[..src.len().min(LOAN + 1)], LOAN as _)
            .unwrap() as usize;
        assert!(n > 0 || src.is_empty());
        src = &src[n..];
        if src.is_empty() {
            break;
        }
        next_page(pages);
    }
}

fn copy_view(bytes: &mut ParagraphBytes, mut data: &mut [u8]) {
    for store in bytes.pages.get_mut() {
        let n = store.copy(0, 0, &mut []).unwrap();
        let (part, tail) = data.split_at_mut(n as usize);
        assert_eq!(store.copy(0, 0, part).unwrap(), n);
        data = tail;
    }
    assert!(data.is_empty());
}
fn paragraph_view(p: &ShapeParagraph, op: u32) -> &str {
    let text = &p.0.view;
    // Transfer the extent of the stable view in representable spans.
    let mut rest = text.len();
    let mut extent = 0;
    loop {
        let part = rest.min(LOAN);
        extent += usize::try_from(text_k::la_text_defaults(op, part as u64, 0).unwrap()).unwrap();
        rest -= part;
        if rest == 0 {
            return &text[..extent];
        }
    }
}
fn checked_slice(text: &str, target: Range<usize>) -> &str {
    let byte = |i| u32::from(text.as_bytes().get(i).copied().unwrap_or(0));
    if !text_k::la_text_slice(
        target.start as u64,
        target.end as u64,
        text.len() as u64,
        byte(target.start),
        byte(target.end),
    )
    .unwrap()
    {
        // Use the host formatter for exactly this Rust slice diagnostic.
        let _ = &text[target.clone()];
        panic!("K refused a valid UTF-8 slice");
    }
    &text[target]
}
fn fallback_span(text: &str, style: &FontStyle) -> Vec<(Range<usize>, FontId)> {
    let mut span = [0; 3];
    if !text_k::la_text_fallback(
        text.len() as u64,
        style.font.0,
        style.size.to_bits(),
        &mut span,
    )
    .unwrap()
    {
        return vec![];
    }
    vec![(
        0..span[0].try_into().unwrap(),
        FontInstance(span[1].try_into().unwrap(), span[2].try_into().unwrap()),
    )]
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
        "",
    );
    ShapeRequest {
        paragraph: i.paragraph.as_str(),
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
    if r.paragraph.len() > LOAN {
        return text_k::la_text_paged_glyph(
            r.target.start as u64,
            r.target.end as u64,
            r.paragraph.len() as u64,
            r.level.0.into(),
            glyph.cluster,
            r.paragraph
                .as_bytes()
                .get(glyph.cluster as usize)
                .copied()
                .unwrap_or(0)
                .into(),
            previous.is_some(),
            previous.unwrap_or(0),
            glyph.advance.to_bits(),
            glyph.x_offset.to_bits(),
            glyph.y_offset.to_bits(),
        )
        .unwrap();
    }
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
    let mut v = Vec::with_capacity(24);
    let (x, y) = (a.request(), b.request());
    let mut both = bounds(&x).to_vec();
    both.extend(bounds(&y));
    v.extend(metadata(&x, a.metric_revision));
    v.extend(metadata(&y, b.metric_revision));
    let (ah, bh) = (a.paragraph.hash(), b.paragraph.hash());
    compare_loans(x.paragraph, y.paragraph, |left, right| {
        text_k::la_text_order_request(op, &both, &v, left, right, ah, bh).unwrap()
    })
    .cmp(&0)
}
fn paragraph_eq(op: u32, a: &str, b: &str, ah: u64, bh: u64, same: bool) -> bool {
    compare_loans(a, b, |left, right| {
        1 - text_k::la_text_pair(op, &[], left, right, ah, bh, same).unwrap()
    }) == 0
}
// A loan ends at the same byte offset on both sides. K compares raw
// bytes, so a UTF-8 scalar may straddle two loans here.
fn compare_loans(a: &str, b: &str, compare: impl Fn(&[u8], &[u8]) -> i32) -> i32 {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        let (x, rest_a) = a.split_at(LOAN.min(a.len()));
        let (y, rest_b) = b.split_at(LOAN.min(b.len()));
        let result = compare(x, y);
        if result != 0 || (rest_a.is_empty() && rest_b.is_empty()) {
            return result;
        }
        (a, b) = (rest_a, rest_b);
    }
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

fn validate(r: &ShapeRequest<'_>, op: u32, font: FontInstance, glyphs: &[Glyph]) -> bool {
    if r.paragraph.len() > LOAN {
        let [start, end, lo, hi] = bounds(r);
        let sample =
            |i: u64| u32::from(r.paragraph.as_bytes().get(i as usize).copied().unwrap_or(0));
        if !text_k::la_text_paged_check(
            start,
            end,
            lo,
            hi,
            r.paragraph.len() as u64,
            r.font.1,
            font.1,
            sample(start),
            sample(end),
            sample(lo),
            sample(hi),
        )
        .unwrap()
        {
            return false;
        }
        let mut previous = None;
        for g in glyphs {
            if !accepted(r, g, previous) {
                return false;
            }
            previous = Some(g.cluster);
        }
        return true;
    }
    let mut v = metadata(r, 0).to_vec();
    v.extend([font.0, font.1]);
    let mut cursor = [0; 2];
    let mut rest = glyphs;
    loop {
        let (part, tail) = rest.split_at(rest.len().min(WINDOW));
        v.truncate(14);
        for g in part {
            v.extend(glyph_words(g));
        }
        let ok = text_k::la_text_validate(op, &bounds(r), &v, r.paragraph.as_bytes(), &mut cursor)
            .unwrap();
        if !ok || tail.is_empty() {
            return ok;
        }
        rest = tail;
    }
}

fn shape_run(em: f32, r: &ShapeRequest<'_>) -> ShapedRun {
    let [start, end, lo, hi] = bounds(r);
    if !text_k::la_text_context(start, end, lo, hi, r.paragraph.len() as u64).unwrap() {
        panic!(
            "assertion failed: req.context.start <= req.target.start && req.target.end <= req.context.end &&\n    req.context.end <= req.paragraph.len()"
        );
    }
    checked_slice(r.paragraph, r.target.clone());
    let bytes = (r.target.end - r.target.start).min(WINDOW);
    let mut words = vec![0; bytes * 5 + 5];
    let mut flags = vec![0; bytes * 2];
    let mut glyphs = Vec::new();
    let mut breaks = Vec::new();
    let mut concat = Vec::new();
    let mut cursor = [start, end, 0, 0];
    loop {
        let mut page = r.clone();
        let mut origin = 0;
        if r.paragraph.len() > LOAN {
            let rest = &r.paragraph.as_bytes()[cursor[0] as usize..cursor[1] as usize];
            assert!(
                text_k::la_text_page(
                    &mut cursor,
                    r.level.0.into(),
                    &rest[..rest.len().min(LOAN + 1)],
                    &rest[rest.len().saturating_sub(LOAN)..]
                )
                .unwrap()
            );
            origin = cursor[2];
            page.paragraph = &r.paragraph[origin as usize..cursor[3] as usize];
            page.shared = None;
            page.target = 0..page.paragraph.len();
            page.context = page.target.clone();
        } else {
            cursor[0] = cursor[1];
        }
        let mut v = encode(8, &page);
        v.extend([em.to_bits(), WINDOW as u32, 0]);
        loop {
            let n = text_k::la_text_shape_window(
                &mut v,
                page.paragraph.as_bytes(),
                &mut words,
                &mut flags,
            )
            .unwrap() as usize;
            assert!(n >= 3, "invalid shaping bounds");
            if origin != 0 && !text_k::la_text_rebase(origin, &mut words[3..n]).unwrap() {
                // K classified an overflowing cluster. Ask the host for
                // this toolchain's TryFromIntError rendering.
                let _ = u32::try_from(cursor[3]).expect("paragraph exceeds cluster range");
                panic!("K refused a representable cluster");
            }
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
            if v[1] == v[2] {
                break;
            }
            assert_ne!(count, 0);
        }
        if cursor[0] == cursor[1] {
            break;
        }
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
    let pages = bytes.pages.get_mut();
    if bytes.view.len() >= LOAN
        && pages.last_mut().unwrap().copy(0, 0, &mut []).unwrap() as usize >= LOAN
    {
        next_page(pages);
    }
    let n = pages
        .last_mut()
        .unwrap()
        .append(0, ch.into(), &mut suffix)
        .unwrap();
    assert_ne!(n, 0);
    bytes
        .view
        .push_str(core::str::from_utf8(&suffix[..n as usize]).unwrap());
}
