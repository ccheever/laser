use laser_style as k;

fn rectangle(r: &Rect) -> k::KsRect {
    k::KsRect {
        xBits: r.x.to_bits(),
        yBits: r.y.to_bits(),
        widthBits: r.width.to_bits(),
        heightBits: r.height.to_bits(),
    }
}
fn unpack(t: k::KsEnvTerm) -> Result<Option<Dimension>, EnvRefusal> {
    let term = match t.tag {
        0 => Dimension::Env(Edge::ALL[t.edge as usize], 0.),
        1 => Dimension::Segment(
            SegmentVar::ALL[t.variable as usize],
            t.x.try_into().unwrap(),
            t.y.try_into().unwrap(),
            0.,
        ),
        2 => Dimension::Region(
            Region::ALL[t.region as usize],
            Edge::ALL[t.edge as usize],
            0.,
        ),
        3 => super::calc::lone_env(super::calc::EnvTerm::TitleBar(
            TitleBarVar::ALL[t.variable as usize],
        )),
        _ => {
            return match t.region {
                0 => Ok(None),
                1 => Err(EnvRefusal::IndexCount),
                2 => Err(EnvRefusal::IndexForm),
                3 => Err(EnvRefusal::IndexRange),
                4 => Err(EnvRefusal::UnknownVariable),
                5 => Err(EnvRefusal::Unlinked),
                _ => unreachable!(),
            }
        }
    };
    Ok(Some(term))
}
pub fn reads_local_region(text: &str) -> bool {
    k::ks_style_env_reads_local_region(text.as_bytes()).unwrap()
}
pub(super) fn term(text: &str) -> Result<Dimension, EnvRefusal> {
    Ok(unpack(k::ks_env_parse_term(text.as_bytes(), session(), true).unwrap())?.unwrap())
}
pub(super) fn named(name: &str, indices: &[&str]) -> Result<Dimension, EnvRefusal> {
    let arg = |i: usize| indices.get(i).copied().unwrap_or_default().as_bytes();
    Ok(unpack(
        k::ks_env_named_term(
            name.as_bytes(),
            arg(0),
            arg(1),
            indices.len().try_into().unwrap_or(u32::MAX),
            session(),
        )
        .unwrap(),
    )?
    .unwrap())
}
pub fn parse(text: &str) -> Result<Option<Dimension>, EnvRefusal> {
    unpack(k::ks_env_parse_term(text.as_bytes(), session(), false).unwrap())
}
pub(crate) fn decode(kind: u8, plus: f32, x: u8, y: u8) -> Option<Dimension> {
    let d =
        k::ks_env_wire_segment(session(), kind.into(), plus.to_bits(), x.into(), y.into()).unwrap();
    match d.tag {
        7 => Some(Dimension::Segment(
            SegmentVar::ALL[d.kind as usize],
            d.x.try_into().unwrap(),
            d.y.try_into().unwrap(),
            f32::from_bits(d.aBits),
        )),
        10 => None,
        _ => unreachable!(),
    }
}
fn measure(env: &Env, d: k::KsDimension, wide: bool) -> (u32, u64) {
    let (h, w) = snapshot(env);
    let mut dst = [0];
    // u8 coordinates can address only the first 255 by 255 rows.
    let grid: Vec<_> = env.segments.iter().take(255 * 255).map(rectangle).collect();
    let rc = k::ks_env_sample(
        &h,
        &w,
        &grid,
        &d,
        session(),
        wide,
        cfg!(target_arch = "aarch64"),
        &mut dst,
    )
    .unwrap();
    (rc, dst[0])
}
fn segment_projection(v: SegmentVar, x: u8, y: u8, plus: f32) -> k::KsDimension {
    k::KsDimension {
        tag: 7,
        kind: v as u32,
        x: x.into(),
        y: y.into(),
        aBits: plus.to_bits(),
        ..Default::default()
    }
}
pub(crate) fn resolve_wide(var: SegmentVar, x: u8, y: u8, env: &Env) -> Option<f64> {
    let (rc, bits) = measure(env, segment_projection(var, x, y, 0.), true);
    match rc {
        0 => Some(f64::from_bits(bits)),
        1 => None,
        _ => unreachable!(),
    }
}
pub(crate) fn resolve(var: SegmentVar, x: u8, y: u8, plus: f32, env: &Env) -> Dimension {
    match measure(env, segment_projection(var, x, y, plus), false) {
        (0, bits) => Dimension::Points(f32::from_bits(bits as u32)),
        (1, _) => Dimension::Auto,
        _ => unreachable!(),
    }
}
pub(crate) fn resolve_inset(d: Dimension, env: &Env) -> Dimension {
    let mut raw = super::cells::projection(&d);
    match &d {
        Dimension::Env(edge, plus) => {
            raw.edge = *edge as u32;
            raw.aBits = plus.to_bits();
        }
        Dimension::Region(r, edge, plus) => {
            raw.kind = *r as u32;
            raw.edge = *edge as u32;
            raw.aBits = plus.to_bits();
        }
        _ => raw.tag = 0,
    }
    let (h, w) = snapshot(env);
    let reply = k::ks_env_substitute(&h, &w, &raw).unwrap();
    match reply.tag {
        2 => Dimension::Points(f32::from_bits(reply.aBits)),
        0 => d,
        _ => unreachable!(),
    }
}
pub fn css(var: SegmentVar, x: u8, y: u8, plus: f32, out: &mut String) {
    let mut dst = vec![0; 64];
    loop {
        let n = k::ks_env_emit_segment(session(), &segment_projection(var, x, y, plus), &mut dst)
            .unwrap();
        if n < -1 {
            dst.resize(usize::try_from(-2 - n).unwrap(), 0);
            continue;
        }
        out.push_str(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap());
        return;
    }
}
static SESSION: std::sync::Mutex<u32> = std::sync::Mutex::new(0);
fn session() -> u32 {
    *SESSION.lock().unwrap()
}
fn transition(op: u32) -> u32 {
    let mut state = SESSION.lock().unwrap();
    let result = k::ks_env_session(*state, op, cfg!(test), cfg!(debug_assertions), &[]).unwrap();
    *state = result as u32;
    (result >> 32) as u32
}
pub fn link() {
    let mut state = SESSION.lock().unwrap();
    *state = k::ks_env_install(*state).unwrap();
}
pub fn linked() -> bool {
    transition(0) == 1
}
pub fn enable_strict_local_insets() {
    transition(2);
}
fn misread(edge: Edge) {
    let mut dst = [0; 256];
    let setting = std::env::var_os("EXACT_STRICT_LOCAL_INSETS").unwrap_or_default();
    let reply = {
        let mut state = SESSION.lock().unwrap();
        let reply = k::ks_env_notify(
            *state,
            edge as u32,
            cfg!(test),
            cfg!(debug_assertions),
            setting.as_encoded_bytes(),
            &mut dst,
        )
        .unwrap();
        *state = reply as u32;
        reply
    };
    let action = (reply >> 32) & 255;
    if action == 0 {
        return;
    }
    let len = reply >> 40;
    let s = std::str::from_utf8(&dst[..usize::try_from(len).unwrap()]).unwrap();
    if action == 2 {
        panic!("{}", s)
    }
    eprintln!("{}", s)
}
fn label(group: u32, i: u32) -> &'static str {
    let mut dst = [0; 384];
    let len = usize::try_from(k::ks_env_label(group, i, &mut dst).unwrap()).unwrap();
    LABELS
        .iter()
        .copied()
        .find(|s| s.as_bytes() == &dst[..len])
        .unwrap()
}
pub fn browser_css(c: super::Comparison, out: &mut String) {
    let mut text = String::new();
    c.css(&mut text);
    let mut stack = vec![0; text.len()];
    let mut dst = vec![0; text.len()];
    loop {
        let n = k::ks_env_emit_regions(text.as_bytes(), &mut stack, &mut dst).unwrap();
        assert!(n < u64::MAX - 1);
        let len = usize::try_from(n).unwrap();
        if len <= dst.len() {
            out.push_str(std::str::from_utf8(&dst[..len]).unwrap());
            return;
        }
        dst.resize(len, 0);
    }
}
fn tree(c: &super::Comparison) -> Vec<u64> {
    c.node()
        .map(|n| super::calc::bridge::flattened(n))
        .unwrap_or_default()
}
pub(super) fn cell_tree(c: &super::Comparison, e: &Env, h: &k::KsEnv, words: &[u32]) -> Vec<u64> {
    let source = tree(c);
    let grid: Vec<_> = e.segments.iter().take(255 * 255).map(rectangle).collect();
    let mut result = vec![0; source.len()];
    let status = k::ks_env_cell_tree(
        h,
        words,
        &grid,
        &source,
        &mut vec![0; 36 + grid.len() * 4],
        &mut result,
    )
    .unwrap();
    assert!(matches!(status & 255, 1 | 2));
    for edge in Edge::ALL {
        if status & (256 << (edge as u32)) != 0 {
            misread(edge);
        }
    }
    result
}
fn grid_inputs(t: &super::grid::GridTracks) -> u32 {
    use super::grid::{
        GridTrack as T, GridTrackComponent as Part, GridTrackMax as Max, GridTrackMin as Min,
    };
    let mut parts = Vec::new();
    let mut tracks = Vec::new();
    let mut pool = Vec::new();
    let mut add = |c: &super::Comparison| {
        let start = u32::try_from(pool.len()).unwrap();
        let data = tree(c);
        pool.push(u64::try_from(data.len()).unwrap());
        pool.extend(data);
        start
    };
    for part in t.components() {
        let (tag, items) = match part {
            Part::Single(v) => (0, std::slice::from_ref(v)),
            Part::Repeat(r) => (1, r.tracks.as_slice()),
        };
        parts.push(k::KsGridTrackComponent {
            tag,
            payload: tracks.len().try_into().unwrap(),
        });
        for item in items {
            let mut r = k::KsGridTrack {
                comparison: u32::MAX,
                minimum: u32::MAX,
                maximum: u32::MAX,
                ..Default::default()
            };
            r.tag = match item {
                T::Fr(_) => 0,
                T::Points(_) => 1,
                T::Percent(_) => 2,
                T::Calc(c) => {
                    r.comparison = add(c);
                    3
                }
                T::Auto => 4,
                T::MinContent => 5,
                T::MaxContent => 6,
                T::FitContent(_) => 7,
                T::MinMax(lo, hi) => {
                    if let Min::Calc(c) = lo {
                        r.minimum = add(c)
                    }
                    if let Max::Calc(c) = hi {
                        r.maximum = add(c)
                    }
                    8
                }
            };
            tracks.push(r);
        }
    }
    let grid = k::KsGridTracks {
        components: 0,
        lineNames: u32::MAX,
        css: u32::MAX,
        ..Default::default()
    };
    k::ks_env_grid_inputs(&grid, &parts, &tracks, &pool).unwrap()
}
fn readers(s: &crate::StyleProps) -> (bool, crate::StyleMask) {
    let mut rows = [k::KsRowValue::default(); 256];
    let mut pool = Vec::new();
    for id in s.mask.iter() {
        let (tag, payload, bits) = match s.get(id) {
            crate::RowValue::Dimension(Dimension::Compare(c)) => {
                let offset = u32::try_from(pool.len()).unwrap();
                let words = tree(&c);
                pool.push(u64::try_from(words.len()).unwrap());
                pool.extend(words);
                (28, 9, offset)
            }
            crate::RowValue::Dimension(d) => (28, super::cells::projection(&d).tag, 0),
            crate::RowValue::Tracks(t) => (33, 0, grid_inputs(&t)),
            _ => continue,
        };
        rows[id as usize] = k::KsRowValue {
            tag,
            payload,
            bits: bits.into(),
        };
    }
    let mut result = crate::StyleMask::EMPTY;
    let flag = k::ks_env_properties(&s.mask.words, &rows, &pool, &mut result.words).unwrap();
    assert!(flag <= 1);
    (flag == 1, result)
}
pub fn uses_env(s: &crate::StyleProps) -> bool {
    readers(s).0
}
pub fn root_font_readers(s: &crate::StyleProps) -> crate::StyleMask {
    readers(s).1
}
