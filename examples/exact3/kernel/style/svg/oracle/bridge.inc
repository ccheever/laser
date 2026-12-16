use exact_kernel_style::{
    style::{Color, ColorValue, Dimension as D, theme, roles, wide, profiled},
    svg::{
        filter::{FilterFn as F, FilterList},
        length::AttributeLength,
        DashArray, Length, MarkerRef, Paint, PaintFallback, PaintOrder, Path, Seg, TransformOrigin,
        ViewBox,
    },
};
use laser_style as k;
pub fn render(mut write: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut dst = vec![0; 64];
    let len = write(&mut dst) as usize;
    if len > dst.len() {
        dst.resize(len, 0);
        assert_eq!(len, write(&mut dst) as usize);
    }
    dst.truncate(len);
    String::from_utf8(dst).unwrap()
}
pub fn length(s: &str) -> Option<Length> {
    let d = k::ks_svg_length(s.as_bytes()).unwrap();
    let x = f32::from_bits(d as u32);
    match d >> 32 {
        1 => Some(Length::Units(x)),
        2 => Some(Length::Percent(x)),
        _ => None,
    }
}
pub fn attribute(a: AttributeLength, s: &str) -> bool {
    let mut words = Vec::new();
    let mut ends = Vec::new();
    for key in a.keywords {
        words.extend_from_slice(key.as_bytes());
        ends.push(words.len() as u32);
    }
    k::ks_svg_attribute(s.as_bytes(), a.list, &words, &ends).unwrap()
}
pub fn pack(d: &D) -> (u64, f32) {
    match d {
        D::Points(v) => (1 << 32 | u64::from(v.to_bits()), 0.),
        D::Percent(v) => (2 << 32 | u64::from(v.to_bits()), 0.),
        D::Calc(p, v) => (3 << 32 | u64::from(p.to_bits()), *v),
        _ => (0, 0.),
    }
}
pub fn resolve(d: &D, basis: f32) -> f32 {
    let (v, e) = pack(d);
    k::ks_svg_resolve(v, e, basis).unwrap()
}
pub fn origin(s: &str) -> Option<TransformOrigin> {
    let mut pair = [0; 2];
    if !k::ks_svg_origin(s.as_bytes(), &mut pair).unwrap() {
        return None;
    }
    Some(TransformOrigin {
        x: axis(pair[0]),
        y: axis(pair[1]),
    })
}
pub fn order(s: &str) -> Option<PaintOrder> {
    let v = k::ks_svg_order(s.as_bytes()).unwrap();
    (v != u32::MAX).then(|| PaintOrder([v as u8, (v >> 8) as u8, (v >> 16) as u8]))
}
pub fn dash(s: &str) -> Option<DashArray> {
    let mut data = [0; 64];
    let n = k::ks_svg_dash(s.as_bytes(), &mut data).unwrap();
    let span=k::ks_svg_dash_snapshot(n,data.len() as u32).unwrap();
    (span.count != u32::MAX).then(|| {
        DashArray(
            data[span.first as usize..(span.first+span.count) as usize]
                .iter()
                .copied()
                .map(f32::from_bits)
                .collect(),
        )
    })
}
pub fn pattern(a: &DashArray, scale: f32) -> Vec<f32> {
    let data = a.0.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let mut dst = vec![0; data.len() * 2];
    let n = k::ks_svg_pattern(&data, scale, &mut dst).unwrap();
    dst.into_iter()
        .take(n as usize)
        .map(f32::from_bits)
        .collect()
}
pub fn marker(s: &str) -> Option<MarkerRef> {
    let mut spans = [0; 4];
    match k::ks_svg_paint(s.as_bytes(), true, &mut spans).unwrap() {
        0 => None,
        1 => Some(MarkerRef(None)),
        4 => Some(MarkerRef(Some(
            s[spans[0] as usize..spans[1] as usize].into(),
        ))),
        _ => unreachable!(),
    }
}
pub(super) fn project_color(value: Option<ColorValue>) -> k::KsColorValue {
    use ColorValue::*;
    let (tag, a, b, c, d) = match value {
        None => (7, 0, 0, 0, 0),
        Some(Fixed(x)) => (0, x.0, 0, 0, 0),
        Some(LightDark(x, y)) => (1, x.0, y.0, 0, 0),
        Some(Role(id)) => (2, id as u32, 0, 0, 0),
        Some(Platform(id)) => (3, id as u32, 0, 0, 0),
        Some(Wide(id)) => (4, id as u32, 0, 0, 0),
        Some(Moving(rgb, alpha)) => (
            5,
            rgb[0] as u16 as u32,
            rgb[1] as u16 as u32,
            rgb[2] as u16 as u32,
            alpha as u32,
        ),
        Some(Profiled(id)) => (6, id as u32, 0, 0, 0),
    };
    k::KsColorValue { tag, a, b, c, d }
}
fn color(s: &str) -> Option<ColorValue> {
    use ColorValue::*;
    let (entries,inside)=theme::svg_table();
    let mut pool=Vec::new();
    let mut rows=Vec::new();
    for entry in entries.iter().flat_map(|t|t.iter()) {
        let start=pool.len() as u32;
        pool.extend(entry.name.bytes());
        let next=pool.len() as u32;
        pool.extend(entry.value.bytes());
        rows.extend([start,entry.name.len() as u32,next,entry.value.len() as u32,entry.kind as u32,entry.role as u32 | ((entry.varies as u32)<<1)]);
    }
    let table=k::KsThemeTable{handle:0,count:(rows.len()/6) as u32};
    let mut scratch=vec![0;s.len().max(pool.len())];
    let a=k::ks_svg_authored(table,&rows,&pool,s.as_bytes(),&profiled::svg_names(),inside,&mut scratch).unwrap();
    let text=if a.entry==u32::MAX {s} else {
        let e=&entries.as_ref().unwrap()[a.entry as usize];
        theme::svg_note(&e.name);
        &e.value
    };
    let authored=match a.tag {
        0=>Some(Fixed(Color(a.bits as u32))),
        1=>Some(LightDark(Color(a.bits as u32),Color((a.bits>>32) as u32))),
        2=>Some(Role(a.bits as u8)),
        3=>Some(roles::parse_platform(text)?),
        4=>Some(wide::parse_wide(text)?),
        6=>Some(profiled::parse_profiled(text)?),
        7=>None,
        _=>unreachable!(),
    };
    let v = k::ks_svg_color(s.as_bytes(), &project_color(authored)).unwrap();
    let x = v.bits;
    Some(match v.tag {
        0 => Fixed(Color(x as u32)),
        1 => LightDark(Color(x as u32), Color((x >> 32) as u32)),
        2 => Role(x as u8),
        3 => Platform(x as u16),
        4 => Wide(x as u16),
        5 => Moving(
            [x as i16, (x >> 16) as i16, (x >> 32) as i16],
            (x >> 48) as u8,
        ),
        6 => Profiled(x as u16),
        7 => return None,
        _ => unreachable!(),
    })
}
pub fn paint(s: &str) -> Option<Paint> {
    let mut spans = [0; 4];
    let tag = k::ks_svg_paint(s.as_bytes(), false, &mut spans).unwrap();
    let id = || s[spans[0] as usize..spans[1] as usize].into();
    let paint = || color(&s[spans[2] as usize..spans[3] as usize]);
    Some(match tag {
        0 => return None,
        1 => Paint::None,
        2 => Paint::CurrentColor,
        3 => Paint::Color(paint()?),
        4 => Paint::Url(id(), PaintFallback::Default),
        5 => Paint::Url(id(), PaintFallback::None),
        6 => Paint::Url(id(), PaintFallback::CurrentColor),
        7 => Paint::Url(id(), PaintFallback::Color(paint()?)),
        _ => unreachable!(),
    })
}
pub fn filters(s: &str) -> Option<FilterList> {
    filter_rows(s,None)
}
pub fn filter_rows(s:&str,link:Option<(bool,bool)>) -> Option<FilterList> {
    let mut data = vec![0; 24];
    let n = loop {
        let n = match link {
            Some((web,linked))=>k::ks_svg_effect_list(s.as_bytes(),web,linked,&mut data).unwrap().count,
            None=>k::ks_filter_list_parse(s.as_bytes(), &mut data).unwrap(),
        };
        if n == u32::MAX {
            return None;
        }
        if n != u32::MAX - 1 {
            break n as usize;
        }
        grow(&mut data)
    };
    let mut v = Vec::with_capacity(n);
    for r in data[..n * 6].chunks_exact(6) {
        let t = &s[r[4] as usize..r[5] as usize];
        let x = f32::from_bits(r[1]);
        v.push(match r[0] {
            1 => F::Url(t.into()),
            2 => F::Blur(x),
            3 => F::Brightness(x),
            4 => F::Contrast(x),
            5 => F::DropShadow(
                x,
                f32::from_bits(r[2]),
                f32::from_bits(r[3]),
                if t.is_empty() { None } else { Some(color(t)?) },
            ),
            6 => F::Grayscale(x),
            7 => F::HueRotate(x),
            8 => F::Invert(x),
            9 => F::Opacity(x),
            10 => F::Saturate(x),
            11 => F::Sepia(x),
            _ => unreachable!(),
        })
    }
    Some(FilterList(v))
}
pub fn shape(
    rect: bool,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    u: Option<f32>,
    v: Option<f32>,
) -> Option<Path> {
    let mut data = [0; 70];
    let flags = u.is_some() as u32 | ((v.is_some() as u32) << 1);
    let n = k::ks_svg_shape(
        rect,
        x,
        y,
        w,
        h,
        u.unwrap_or(0.),
        v.unwrap_or(0.),
        flags,
        &mut data,
    )
    .unwrap();
    if n == 0 {
        return None;
    }
    Some(segments(&data[..n as usize * 7]))
}
pub(super) fn segments(data: &[u32]) -> Path {
    Path(
        data.chunks_exact(7)
            .enumerate()
            .map(|(index,r)| {
                let span=k::KsSpan{first:0,count:(data.len()/7) as u32};
                let mut point=k::KsVec2::default();
                assert!(k::ks_svg_vertex(span,index as u32,data,&mut point).unwrap());
                let (x,y)=(f32::from_bits(point.xBits),f32::from_bits(point.yBits));
                let f = |i: usize| f32::from_bits(r[i]);
                match r[0] {
                    1 => Seg::Move(x, y),
                    2 => Seg::Line(x, y),
                    3 => Seg::Cubic(f(1), f(2), f(3), f(4), x, y),
                    4 => Seg::Close,
                    _ => unreachable!(),
                }
            })
            .collect(),
    )
}
pub fn motion(s: &str) -> Option<exact_motion::PathValue> {
    let mut rows = vec![0; 112];
    let mut cmds = vec![0; 72];
    let n = loop {
        let n = k::ks_svg_motion(s.as_bytes(), &mut rows, &mut cmds).unwrap();
        if n == 0 {
            return None;
        }
        if n != u32::MAX {
            break n as usize;
        }
        grow(&mut rows);
        grow(&mut cmds);
    };
    Some(exact_motion::PathValue(
        cmds[..9 * n]
            .chunks_exact(9)
            .map(|r| exact_motion::PathCommand {
                verb: r[0] as u8,
                args: std::array::from_fn(|j| f32::from_bits(r[j + 1]) as f64),
            })
            .collect(),
    ))
}
pub fn view_box(s: &str) -> Option<ViewBox> {
    let mut data = [0; 4];
    if !k::ks_svg_view_box(s.as_bytes(), &mut data).unwrap() {
        return None;
    }
    let [x, y, width, height] = data.map(f32::from_bits);
    Some(ViewBox {
        x,
        y,
        width,
        height,
    })
}
pub fn path(s: &str, whole: bool) -> (Path, Vec<usize>) {
    let mut rows = vec![0; 112];
    let mut cmds = vec![0; 72];
    let n = loop {
        let n = k::ks_svg_read(s.as_bytes(), whole, &mut rows, &mut cmds).unwrap();
        if n != u64::MAX {
            break n;
        }
        grow(&mut rows);
        grow(&mut cmds);
    };
    (
        segments(&rows[..7 * n as u32 as usize]),
        cmds[..9 * (n >> 32) as usize]
            .chunks_exact(9)
            .map(|r| r[8] as usize)
            .collect(),
    )
}
pub fn points(s: &str) -> Vec<(f32, f32)> {
    let mut data = vec![0; 16];
    let n = loop {
        let n = k::ks_svg_points(s.as_bytes(), &mut data).unwrap();
        if n != u32::MAX {
            break n as usize;
        }
        grow(&mut data);
    };
    data[..n * 2]
        .chunks_exact(2)
        .map(|r| (f32::from_bits(r[0]), f32::from_bits(r[1])))
        .collect()
}
pub fn point(
    o: &TransformOrigin,
    (a, b, w, h): (f32, f32, f32, f32),
    translate: bool,
) -> (f32, f32) {
    let (x, dx) = pack(&o.x);
    let (y, dy) = pack(&o.y);
    let bits = k::ks_transform_origin_point(x, y, dx, dy, a, b, w, h, translate).unwrap();
    (
        f32::from_bits(bits as u32),
        f32::from_bits((bits >> 32) as u32),
    )
}

pub fn axis(x: u64) -> D {
    let v = f32::from_bits(x as u32);
    match x >> 32 {
        1 => D::Points(v),
        2 => D::Percent(v),
        _ => unreachable!(),
    }
}
pub(super) fn grow(words: &mut Vec<u32>) {
    let size = words.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(size > words.len(), "SVG storage exhausted");
    words.resize(size, 0);
}
