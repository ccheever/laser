fn call(v: &[u32], text: &str) -> [u32; 16] {
    let mut dst = [0; 16];
    let n = text_k::la_text_call(v, text.as_bytes(), &mut dst, &mut []).unwrap();
    assert!(n > 0);
    dst
}
fn wide(d: &[u32]) -> u64 {
    u64::from(d[0]) | (u64::from(d[1]) << 32)
}
fn font_cmd(index: u32, italic: bool) -> [u32; 16] {
    call(&[1, index, italic as u32], "")
}
fn reserve_paragraph(n: usize, default: bool) -> ShapeParagraph {
    let count = text_k::la_text_defaults(9, n.try_into().unwrap(), default.into()).unwrap();
    let capacity = count.checked_sub(1).expect("paragraph exceeds K capacity");
    ShapeParagraph(alloc::rc::Rc::new(ParagraphBytes {
        text: String::with_capacity(capacity.try_into().unwrap()),
        hash: 0,
    }))
}
fn paragraph(text: &str, owned: bool) -> ShapeParagraph {
    index(text.len());
    let mut store = vec![0; text.len()];
    let mut dst = [0; 3];
    assert!(text_k::la_text_from(text.as_bytes(), &mut store, owned, &mut dst).unwrap());
    store.truncate(dst[2] as usize);
    ShapeParagraph(alloc::rc::Rc::new(ParagraphBytes {
        text: String::from_utf8(store).unwrap(),
        hash: wide(&dst),
    }))
}
fn paragraph_view(p: &ShapeParagraph, op: u32) -> &str {
    let n = text_k::la_text_defaults(op, index(p.0.text.len()).into(), 0).unwrap();
    &p.0.text[..usize::try_from(n).unwrap()]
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
    let d = call(
        &[
            13,
            index(i.target.start),
            index(i.target.end),
            index(i.context.start),
            index(i.context.end),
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
        target: d[0] as usize..d[1] as usize,
        context: d[2] as usize..d[3] as usize,
        font: FontInstance(d[4], d[5]),
        features: FeatureSetId(d[6]),
        level: BidiLevel(d[7].try_into().unwrap()),
        script: Script(d[8]),
        lang: Lang(d[9]),
    }
}
fn key(r: &ShapeRequest<'_>, revision: u64) -> [u32; 12] {
    [
        index(r.target.start),
        index(r.target.end),
        index(r.context.start),
        index(r.context.end),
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
    v.extend(key(r, 0));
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
    v.extend(key(&a.request(), a.metric_revision));
    v.extend(key(&b.request(), b.metric_revision));
    let mut text = a.paragraph.as_str().to_owned();
    v.push(index(text.len()));
    text.push_str(&b.paragraph);
    for hash in [a.paragraph.hash(), b.paragraph.hash()] {
        v.extend([hash as u32, (hash >> 32) as u32]);
    }
    (call(&v, &text)[0] as i32).cmp(&0)
}
fn shape_run(em: f32, r: &ShapeRequest<'_>) -> ShapedRun {
    let mut v = encode(8, r);
    v.push(em.to_bits());
    let capacity = r.paragraph.len() * 5 + 3;
    index(capacity);
    let mut words = vec![0; capacity];
    let mut flags = vec![0; r.paragraph.len() * 2];
    let n =
        text_k::la_text_call(&v, r.paragraph.as_bytes(), &mut words, &mut flags).unwrap() as usize;
    assert!(n >= 3, "invalid shaping bounds");
    let glyphs = words[3..n]
        .chunks_exact(5)
        .map(|w| Glyph {
            id: w[0],
            advance: f32::from_bits(w[1]),
            x_offset: f32::from_bits(w[2]),
            y_offset: f32::from_bits(w[3]),
            cluster: w[4],
        })
        .collect();
    let count = words[2] as usize;
    let bits = |s: &[u8]| Some(s.iter().map(|b| *b != 0).collect());
    ShapedRun {
        glyphs,
        font: FontInstance(words[0], words[1]),
        unsafe_to_break: bits(&flags[..count]),
        unsafe_to_concat: bits(&flags[count..2 * count]),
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
    let count = p.len();
    let mut store = p.as_bytes().to_vec();
    let shared = alloc::rc::Rc::strong_count(&p.0) > 1;
    index(count * 2 + 4);
    store.resize(count * 2 + 4, 0);
    let mut dst = [0; 5];
    assert!(
        text_k::la_text_append(
            &mut store,
            index(count),
            p.hash(),
            shared,
            ch as u32,
            &mut dst
        )
        .unwrap()
    );
    let start = dst[0] as usize;
    let end = start + dst[1] as usize;
    let updated = ParagraphBytes {
        text: core::str::from_utf8(&store[start..end]).unwrap().into(),
        hash: wide(&dst[2..]),
    };
    if dst[4] != 0 {
        *alloc::rc::Rc::get_mut(&mut p.0).unwrap() = updated;
    } else {
        p.0 = alloc::rc::Rc::new(updated);
    }
}
