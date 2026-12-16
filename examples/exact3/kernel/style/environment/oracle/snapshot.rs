const HEAD: usize = 43;
fn rect_words(r: Rect) -> [u32; 4] {
    [r.x, r.y, r.width, r.height].map(f32::to_bits)
}
fn rect_from(v: &[u32]) -> Rect {
    let [x, y, width, height] = std::array::from_fn(|i| f32::from_bits(v[i]));
    Rect {
        x,
        y,
        width,
        height,
    }
}
fn project(
    e: &Env,
    op: u32,
    a: u32,
    b: u32,
    v: &[u32],
    src: &[Rect],
) -> (k::KsEnv, [u32; HEAD], Vec<k::KsRect>) {
    let mut header = k::KsEnv {
        topBits: e.top.to_bits(),
        rightBits: e.right.to_bits(),
        bottomBits: e.bottom.to_bits(),
        leftBits: e.left.to_bits(),
        cols: e.cols.into(),
        rows: e.rows.into(),
        viewportWidthBits: e.viewport_width.to_bits(),
        viewportHeightBits: e.viewport_height.to_bits(),
        cellBorders: e.cell_borders.into(),
        cellSpaces: e.cell_spaces.into(),
        borderScale: e.border_scale.is_some().into(),
        controlTextStyles: e.control_text_styles.is_some().into(),
        buttonFonts: e.button_fonts.is_some().into(),
        screen: e.screen.is_some().into(),
        regions: e.regions.is_some().into(),
        titlebarArea: e.titlebar_area.is_some().into(),
        rootFontSizeBits: e.root_font_size.to_bits(),
        rootLocal: e.root_local.is_some().into(),
        local: e.local.is_some().into(),
        ..Default::default()
    };
    let inset = |q: [f32; 4]| {
        let [top, right, bottom, left] = q.map(f32::to_bits);
        k::KsEnvInsets {
            top,
            right,
            bottom,
            left,
        }
    };
    let [r0, r1, r2, r3, r4] = e.regions.unwrap_or_default().map(inset);
    let insets = [
        r0,
        r1,
        r2,
        r3,
        r4,
        inset(e.root_local.unwrap_or_default()),
        inset(e.local.unwrap_or_default()),
    ];
    let c = e.control_text_styles.as_ref();
    let buttons = e.button_fonts.as_ref();
    let fonts = [
        c.map(|c| &c.field),
        c.map(|c| &c.textarea),
        c.map(|c| &c.button),
        buttons.and_then(|b| b.mini.as_ref()),
        buttons.and_then(|b| b.small.as_ref()),
        buttons.and_then(|b| b.medium.as_ref()),
        buttons.and_then(|b| b.large.as_ref()),
    ]
    .map(|f| k::KsEnvFontSlot {
        present: f.is_some().into(),
        sizeBits: f.map_or(0, |f| f.size.to_bits()),
    });
    let (x, y) = e.screen.unwrap_or_default();
    let screen = k::KsVec2 {
        xBits: x.to_bits(),
        yBits: y.to_bits(),
    };
    let title = e.titlebar_area.as_ref().map(rectangle).unwrap_or_default();
    let mut words = [0; HEAD];
    let source: Vec<_> = src.iter().map(rectangle).collect();
    let mut arena = vec![k::KsRect::default(); src.len()];
    assert!(k::ks_env_project(
        &mut header,
        &insets,
        &fonts,
        screen,
        title,
        e.border_scale.unwrap_or_default().to_bits(),
        op,
        a,
        b,
        v,
        &source,
        &mut arena,
        &mut words
    )
    .unwrap());
    (header, words, arena)
}
pub(super) fn snapshot(e: &Env) -> (k::KsEnv, [u32; HEAD]) {
    let (h, w, _) = project(e, 8, 0, 0, &[], &[]);
    (h, w)
}
fn rect_output(r: &k::KsRect) -> Rect {
    Rect {
        x: f32::from_bits(r.xBits),
        y: f32::from_bits(r.yBits),
        width: f32::from_bits(r.widthBits),
        height: f32::from_bits(r.heightBits),
    }
}
fn finite(e: &Env) -> bool {
    let (h, w) = snapshot(e);
    let mut chunks = e.segments.chunks(u32::MAX as usize);
    loop {
        let grid: Vec<_> = chunks
            .next()
            .unwrap_or_default()
            .iter()
            .map(rectangle)
            .collect();
        if !k::ks_env_finite_rows(&h, &w, &grid).unwrap() {
            return false;
        }
        if chunks.len() == 0 {
            return true;
        }
    }
}
fn unpack_env(h: k::KsEnv, w: &[u32], grid: &[k::KsRect], old: Option<&Env>) -> Env {
    let f = f32::from_bits;
    let quad = |at: u32| std::array::from_fn(|i| f(w[at as usize + i]));
    let some = |i: u32| i != u32::MAX;
    Env {
        top: f(h.topBits),
        right: f(h.rightBits),
        bottom: f(h.bottomBits),
        left: f(h.leftBits),
        cols: h.cols.try_into().unwrap(),
        rows: h.rows.try_into().unwrap(),
        segments: grid.iter().map(rect_output).collect(),
        viewport_width: f(h.viewportWidthBits),
        viewport_height: f(h.viewportHeightBits),
        cell_borders: h.cellBorders != 0,
        cell_spaces: h.cellSpaces != 0,
        border_scale: some(h.borderScale).then(|| f(w[h.borderScale as usize])),
        control_text_styles: some(h.controlTextStyles).then(|| {
            let c = old.unwrap().control_text_styles.as_ref().unwrap();
            crate::ControlTextStyles {
                field: copy_font(&h, w, 0, Some(&c.field)).unwrap(),
                textarea: copy_font(&h, w, 1, Some(&c.textarea)).unwrap(),
                button: copy_font(&h, w, 2, Some(&c.button)).unwrap(),
            }
        }),
        button_fonts: some(h.buttonFonts).then(|| {
            let b = old.unwrap().button_fonts.as_ref().unwrap();
            crate::ButtonFonts {
                mini: copy_font(&h, w, 3, b.mini.as_ref()),
                small: copy_font(&h, w, 4, b.small.as_ref()),
                medium: copy_font(&h, w, 5, b.medium.as_ref()),
                large: copy_font(&h, w, 6, b.large.as_ref()),
            }
        }),
        screen: some(h.screen).then(|| (f(w[h.screen as usize]), f(w[h.screen as usize + 1]))),
        regions: some(h.regions).then(|| std::array::from_fn(|j| quad(h.regions + 4 * j as u32))),
        titlebar_area: some(h.titlebarArea).then(|| rect_from(&w[h.titlebarArea as usize..])),
        root_font_size: f(h.rootFontSizeBits),
        root_local: some(h.rootLocal).then(|| quad(h.rootLocal)),
        local: some(h.local).then(|| quad(h.local)),
    }
}
fn replace(e: &Env, op: u32, a: u32, b: u32, v: &[u32]) -> Env {
    replace_rows(e, op, a, b, v, &e.segments)
}
fn replace_rows(e: &Env, op: u32, a: u32, b: u32, v: &[u32], src: &[Rect]) -> Env {
    let mut chunks = src.chunks(u32::MAX as usize);
    let (h, w, grid) = project(e, op, a, b, v, chunks.next().unwrap_or_default());
    let mut result = unpack_env(h, &w, &grid, Some(e));
    for chunk in chunks {
        let (_, _, rows) = project(e, op, a, b, v, chunk);
        result.segments.extend(rows.iter().map(rect_output));
    }
    result
}
fn read(e: &Env, kind: u32, edge: Edge) -> f32 {
    let (h, w) = snapshot(e);
    let word = k::ks_env_read(&h, &w, kind, edge as u32).unwrap();
    match word >> 32 {
        0 => (),
        1 => misread(edge),
        _ => unreachable!(),
    }
    f32::from_bits(word as u32)
}
fn axes(o: crate::AxisOffer) -> (u32, u32) {
    match o {
        crate::AxisOffer::Definite(v) => (1, v.to_bits()),
        _ => (0, 0),
    }
}
impl Clone for Env {
    fn clone(&self) -> Self {
        replace(self, 8, 0, 0, &[])
    }
}
fn copy_font(
    h: &k::KsEnv,
    words: &[u32],
    slot: u32,
    input: Option<&crate::ControlFont>,
) -> Option<crate::ControlFont> {
    let (family, id, weight, style) = input.map_or(("", 0, 0, 0), |font| {
        (
            font.family.as_str(),
            font.family_id.into(),
            font.weight.into(),
            font.style as u32,
        )
    });
    let mut dst = vec![0; family.len()];
    let mut fields = [0; 4];
    let mut pos = 0;
    loop {
        let tail = &family[pos..];
        let n = tail.floor_char_boundary(u32::MAX as usize);
        let rc = k::ks_env_copy_font(
            h,
            words,
            slot,
            id,
            weight,
            style,
            &tail.as_bytes()[..n],
            &mut dst[pos..pos + n],
            &mut fields,
        )
        .unwrap();
        if rc == 1 {
            return None;
        }
        assert_eq!(rc, 2 + n as u64);
        pos += n;
        if pos == family.len() {
            break;
        }
    }
    Some(crate::ControlFont {
        family: String::from_utf8(dst).unwrap(),
        family_id: fields[0].try_into().unwrap(),
        weight: fields[1].try_into().unwrap(),
        style: crate::FontStyle::ALL[fields[2] as usize],
        size: f32::from_bits(fields[3]),
    })
}
