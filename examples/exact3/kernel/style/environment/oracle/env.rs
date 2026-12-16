use laser_style as k;

fn rectangle(r: &Rect) -> k::KsRect {
    k::KsRect {
        xBits: r.x.to_bits(),
        yBits: r.y.to_bits(),
        widthBits: r.width.to_bits(),
        heightBits: r.height.to_bits(),
    }
}
fn unpack(v: u32) -> Result<Option<Dimension>, EnvRefusal> {
    let kind = (v >> 16) as usize & 255;
    let edge = (v >> 8) as usize & 255;
    let term = match v >> 24 {
        0 => {
            return match v {
                0 => Ok(None),
                1 => Err(EnvRefusal::IndexCount),
                2 => Err(EnvRefusal::IndexForm),
                3 => Err(EnvRefusal::IndexRange),
                4 => Err(EnvRefusal::UnknownVariable),
                5 => Err(EnvRefusal::Unlinked),
                _ => unreachable!(),
            }
        }
        5 => Dimension::Env(Edge::ALL[edge], 0.),
        6 => Dimension::Region(Region::ALL[kind], Edge::ALL[edge], 0.),
        7 => Dimension::Segment(SegmentVar::ALL[kind], v as u8, edge as u8, 0.),
        9 => super::calc::lone_env(super::calc::EnvTerm::TitleBar(TitleBarVar::ALL[kind])),
        _ => unreachable!(),
    };
    Ok(Some(term))
}
pub fn reads_local_region(text: &str) -> bool {
    k::ks_style_env_reads_local_region(text.as_bytes()).unwrap()
}
pub(super) fn term(text: &str) -> Result<Dimension, EnvRefusal> {
    parse(text)?.ok_or(EnvRefusal::UnknownVariable)
}
pub(super) fn named(name: &str, indices: &[&str]) -> Result<Dimension, EnvRefusal> {
    let arg = |i: usize| indices.get(i).copied().unwrap_or_default().as_bytes();
    unpack(
        k::ks_env_named(
            name.as_bytes(),
            arg(0),
            arg(1),
            indices.len().try_into().unwrap(),
            linked(),
        )
        .unwrap(),
    )?
    .ok_or(EnvRefusal::UnknownVariable)
}
pub fn parse(text: &str) -> Result<Option<Dimension>, EnvRefusal> {
    unpack(k::ks_style_env_parse(text.as_bytes(), linked()).unwrap())
}
pub(crate) fn decode(kind: u8, plus: f32, x: u8, y: u8) -> Option<Dimension> {
    let v = k::ks_env_decode(kind.into(), x.into(), y.into(), linked()).unwrap();
    SegmentVar::ALL
        .get(v as usize)
        .map(|v| Dimension::Segment(*v, x, y, plus))
}
pub(crate) fn resolve_wide(var: SegmentVar, x: u8, y: u8, env: &Env) -> Option<f64> {
    if !linked() {
        return None;
    }
    let r = rectangle(env.segment(x, y)?);
    Some(f64::from_bits(
        k::ks_env_resolve_wide(var as u32, r).unwrap(),
    ))
}
fn points(base: f64, plus: f32) -> Dimension {
    Dimension::Points(f32::from_bits(
        k::ks_env_points(base.to_bits(), plus.to_bits()).unwrap(),
    ))
}
pub(crate) fn resolve(var: SegmentVar, x: u8, y: u8, plus: f32, env: &Env) -> Dimension {
    resolve_wide(var, x, y, env).map_or(Dimension::Auto, |base| points(base, plus))
}
pub(crate) fn resolve_inset(d: Dimension, env: &Env) -> Dimension {
    match d {
        Dimension::Env(edge, plus) => points(env.inset(edge) as f64, plus),
        Dimension::Region(r, edge, plus) => points(env.region_inset(r, edge) as f64, plus),
        other => other,
    }
}
pub fn css(var: SegmentVar, x: u8, y: u8, plus: f32, out: &mut String) {
    let mut dst = vec![0; 64];
    loop {
        let n = k::ks_style_env_css(
            var as u32,
            x.into(),
            y.into(),
            plus.to_bits(),
            linked(),
            &mut dst,
        )
        .unwrap();
        if n < -1 {
            dst.resize((-2 - n) as usize, 0);
            continue;
        }
        out.push_str(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap());
        return;
    }
}
static SESSION: std::sync::Mutex<u32> = std::sync::Mutex::new(0);
fn transition(op: u32) -> u32 {
    let mut state = SESSION.lock().unwrap();
    let setting = if op == 3 {
        std::env::var_os("EXACT_STRICT_LOCAL_INSETS").unwrap_or_default()
    } else {
        Default::default()
    };
    let result = k::ks_env_session(
        *state,
        op,
        cfg!(test),
        cfg!(debug_assertions),
        setting.as_encoded_bytes(),
    )
    .unwrap();
    *state = result as u32;
    (result >> 32) as u32
}
pub fn link() {
    transition(1);
}
pub fn linked() -> bool {
    transition(0) == 1
}
pub fn enable_strict_local_insets() {
    transition(2);
}
fn misread(edge: Edge) {
    let action = transition(3);
    if action == 0 {
        return;
    }
    let mut dst = [0; 256];
    let len = k::ks_env_diagnostic(edge as u32, action == 1, &mut dst).unwrap();
    let s = std::str::from_utf8(&dst[..len as usize]).unwrap();
    if action == 2 {
        panic!("{}", s)
    }
    eprintln!("{}", s)
}
fn label(group: u32, i: u32) -> &'static str {
    let mut dst = [0; 384];
    let len = k::ks_env_label(group, i, &mut dst).unwrap() as usize;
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
        let n = k::ks_style_env_browser_css(text.as_bytes(), &mut stack, &mut dst).unwrap();
        assert!(n < u64::MAX - 1);
        let len = n as usize;
        if len <= dst.len() {
            out.push_str(std::str::from_utf8(&dst[..len]).unwrap());
            return;
        }
        dst.resize(len, 0);
    }
}
fn readers(s: &crate::StyleProps) -> (bool, crate::StyleMask) {
    let mut rows = [255u32; 256];
    for id in s.mask.iter() {
        rows[id as usize] = match s.get(id) {
            crate::RowValue::Dimension(Dimension::Compare(c)) => {
                let tree = c
                    .node()
                    .map(|n| super::calc::bridge::flattened(n, None))
                    .unwrap_or_default();
                9 | (k::ks_env_dependencies(&tree).unwrap() << 8)
            }
            crate::RowValue::Dimension(d) => super::cells::projection(&d).tag,
            crate::RowValue::Tracks(t) => 254 | (u32::from(t.reads_rem()) << 9),
            _ => 255,
        }
    }
    let mut result = crate::StyleMask::EMPTY;
    let flag = k::ks_env_readers(&s.mask.words, &rows, &mut result.words).unwrap();
    assert!(flag <= 1);
    (flag == 1, result)
}
pub fn uses_env(s: &crate::StyleProps) -> bool {
    readers(s).0
}
pub fn root_font_readers(s: &crate::StyleProps) -> crate::StyleMask {
    readers(s).1
}
