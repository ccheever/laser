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
fn reference(present: bool, at: u32) -> u32 {
    if present {
        at
    } else {
        u32::MAX
    }
}
fn snapshot(e: &Env) -> (k::KsEnv, Vec<u32>) {
    let mut w = vec![0; HEAD];
    if let Some(r) = e.regions {
        for (i, v) in r.iter().flatten().enumerate() {
            w[i] = v.to_bits()
        }
    }
    if let Some((x, y)) = e.screen {
        w[20] = x.to_bits();
        w[21] = y.to_bits()
    }
    if let Some(r) = e.titlebar_area {
        w[22..26].copy_from_slice(&rect_words(r))
    }
    if let Some(q) = e.root_local {
        w[26..30].copy_from_slice(&q.map(f32::to_bits))
    }
    if let Some(q) = e.local {
        w[30..34].copy_from_slice(&q.map(f32::to_bits))
    }
    if let Some(b) = e.border_scale {
        w[34] = b.to_bits()
    }
    if let Some(c) = &e.control_text_styles {
        for (i, font) in [&c.field, &c.textarea, &c.button].iter().enumerate() {
            w[35 + i] = font.size.to_bits()
        }
    }
    if let Some(b) = &e.button_fonts {
        for (i, f) in [&b.mini, &b.small, &b.medium, &b.large].iter().enumerate() {
            if let Some(font) = f {
                w[38 + i] = font.size.to_bits();
                w[42] |= 1 << i
            }
        }
    }
    w.extend(e.segments.iter().copied().flat_map(rect_words));
    let header = k::KsEnv {
        topBits: e.top.to_bits(),
        rightBits: e.right.to_bits(),
        bottomBits: e.bottom.to_bits(),
        leftBits: e.left.to_bits(),
        cols: e.cols.into(),
        rows: e.rows.into(),
        segments: HEAD as u32,
        viewportWidthBits: e.viewport_width.to_bits(),
        viewportHeightBits: e.viewport_height.to_bits(),
        cellBorders: e.cell_borders.into(),
        cellSpaces: e.cell_spaces.into(),
        borderScale: reference(e.border_scale.is_some(), 34),
        controlTextStyles: reference(e.control_text_styles.is_some(), 35),
        buttonFonts: reference(e.button_fonts.is_some(), 38),
        screen: reference(e.screen.is_some(), 20),
        regions: reference(e.regions.is_some(), 0),
        titlebarArea: reference(e.titlebar_area.is_some(), 22),
        rootFontSizeBits: e.root_font_size.to_bits(),
        rootLocal: reference(e.root_local.is_some(), 26),
        local: reference(e.local.is_some(), 30),
    };
    (header, w)
}
fn unpack_env(h: k::KsEnv, w: &[u32], old: Option<&Env>) -> Env {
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
        segments: w[h.segments as usize..]
            .chunks_exact(4)
            .map(rect_from)
            .collect(),
        viewport_width: f(h.viewportWidthBits),
        viewport_height: f(h.viewportHeightBits),
        cell_borders: h.cellBorders != 0,
        cell_spaces: h.cellSpaces != 0,
        border_scale: some(h.borderScale).then(|| f(w[h.borderScale as usize])),
        control_text_styles: some(h.controlTextStyles)
            .then(|| old.unwrap().control_text_styles.clone().unwrap()),
        button_fonts: some(h.buttonFonts).then(|| old.unwrap().button_fonts.clone().unwrap()),
        screen: some(h.screen).then(|| (f(w[h.screen as usize]), f(w[h.screen as usize + 1]))),
        regions: some(h.regions).then(|| std::array::from_fn(|j| quad(h.regions + 4 * j as u32))),
        titlebar_area: some(h.titlebarArea).then(|| rect_from(&w[h.titlebarArea as usize..])),
        root_font_size: f(h.rootFontSizeBits),
        root_local: some(h.rootLocal).then(|| quad(h.rootLocal)),
        local: some(h.local).then(|| quad(h.local)),
    }
}
fn replace(e: &Env, op: u32, a: u32, b: u32, v: &[u32]) -> Env {
    let (mut h, old) = snapshot(e);
    let mut dst = vec![0; old.len()];
    let mut n = k::ks_env_replace(&mut h, &old, op, a, b, v, &mut dst).unwrap() as usize;
    if n > dst.len() {
        dst.resize(n, 0);
        n = k::ks_env_replace(&mut h, &old, op, a, b, v, &mut dst).unwrap() as usize;
    }
    assert!(n >= HEAD);
    unpack_env(h, &dst[..n], Some(e))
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
