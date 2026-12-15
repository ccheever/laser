use crate::{
    document,
    geometry::{Frame, Frames},
    lc as k, property,
};
pub fn html(c: &C) -> String {
    let mut page = Page::default();
    page.push(c);
    let mut stack = vec![0; page.e.len() / 5];
    let mut buf = vec![0; 128 + page.p.len() * 5 + page.text.len() + page.e.len() * 9];
    loop {
        let n = k::lc_controls_browser_html(
            &page.e,
            &page.p,
            &page.x,
            &page.extra,
            &page.text,
            &mut stack,
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        buf.truncate(n.try_into().unwrap());
        return String::from_utf8(buf).unwrap();
    }
}
pub fn count(c: &C) -> usize {
    let mut page = Page::default();
    page.push(c);
    k::lc_controls_count(&page.e).unwrap().try_into().unwrap()
}
pub fn client(s: &[u8]) -> Result<Option<Frame>, String> {
    let mut r = [0; 6];
    match k::lc_controls_client_frame(s, &mut r).unwrap() {
        0 => Ok(None),
        1 => Ok(Some(Frame::new(
            r[..4].try_into().unwrap(),
            [r[4], r[5]],
            None,
        ))),
        -3 => Err("browser frame was not an array".into()),
        -4 => Err("invalid layout unit in a browser frame".into()),
        -5 => Err("browser frame needs four coordinates and two extents".into()),
        _ => Err("invalid JSON".into()),
    }
}
pub fn write(frames: &Frames) -> String {
    let mut rows = Vec::new();
    for f in frames {
        if let Some(f) = f {
            rows.push(1);
            rows.extend(f.rect);
            rows.extend(f.scroll)
        } else {
            rows.extend([0; 7])
        }
    }
    let mut buf = vec![0; frames.len() * 74];
    let n = k::lc_controls_write_frames(&rows, &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
pub fn union(a: Option<[i32; 4]>, b: [i32; 4]) -> Option<[i32; 4]> {
    let mut dst = [0; 4];
    assert!(
        k::lc_controls_read_union(a.as_ref().map_or(&[][..], |x| &x[..]), &b, &mut dst).unwrap()
    );
    Some(dst)
}
pub fn control_extent(
    rev: bool,
    size: i32,
    [left, right]: [i32; 2],
    [low, high]: [i32; 2],
    content: Option<(i32, i32)>,
) -> i32 {
    let (first, last) = content.unwrap_or_default();
    k::lc_controls_read_axis_extent(
        rev,
        size,
        left,
        right,
        low,
        high,
        content.is_some(),
        first,
        last,
    )
    .unwrap()
    .try_into()
    .expect("invalid clamp bounds")
}
pub fn control_size(units: u32) -> property::Size {
    let v = k::lc_controls_families_size(units).unwrap();
    if v < 0 {
        let _ = u16::try_from(v).unwrap();
    }
    if v < 65536 {
        property::Size::Px(v as u16)
    } else {
        property::Size::Units(v as u16)
    }
}
