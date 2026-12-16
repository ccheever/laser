use crate::lc as k;

pub fn names() -> Vec<&'static str> {
    let mut ends = [0u32; 76];
    let count = k::lc_computed_labels(LABELS.as_bytes(), &mut ends).unwrap();
    let mut start = 0;
    ends[..usize::try_from(count).unwrap()]
        .iter()
        .map(|&end| {
            let name = &LABELS[start..end as usize];
            start = end as usize;
            name
        })
        .collect()
}

fn text(capacity: usize, call: impl FnMut(&mut [u8]) -> i64) -> String {
    page(capacity, call).expect("fixed-size scalar")
}
fn page(mut capacity: usize, mut call: impl FnMut(&mut [u8]) -> i64) -> Option<String> {
    loop {
        if capacity > WINDOW {
            return None;
        }
        let mut buf = vec![0; capacity];
        match call(&mut buf) {
            -1 => capacity *= 2,
            -2 => panic!("balanced repeat()"),
            -3 => panic!("repeat(count, tracks)"),
            -4 => panic!("capacity overflow"),
            n => {
                buf.truncate(usize::try_from(n).unwrap());
                return Some(String::from_utf8(buf).unwrap());
            }
        }
    }
}
pub fn expand(s: &str) -> String {
    page(32 + s.len(), |dst| {
        k::lc_computed_expand_repeats(s.as_bytes(), dst).unwrap()
    })
    .unwrap_or_else(|| expand_parts(s, WINDOW))
}
pub fn agree(a: &str, b: &str) -> bool {
    if a.len().max(b.len()) > WINDOW {
        return agree_parts(a, b, WINDOW);
    }
    k::lc_computed_agree(a.as_bytes(), b.as_bytes()).unwrap()
}
pub fn measurement(bits: u32, percent: bool) -> String {
    text(48, |dst| {
        k::lc_computed_measurement(bits, percent, dst).unwrap()
    })
}
pub fn browser_value(values: &[Option<String>], row: usize) -> String {
    let item = values[row].as_deref();
    let style_index = k::lc_computed_border_index(row as u32).unwrap();
    let style = if style_index == u32::MAX {
        ""
    } else {
        values[style_index as usize].as_deref().unwrap_or_default()
    };
    let style = large_page(style);
    page(32 + item.unwrap_or_default().len(), |dst| {
        k::lc_computed_browser(
            row as u32,
            item.is_some(),
            item.unwrap_or_default().as_bytes(),
            style.as_bytes(),
            dst,
        )
        .unwrap()
    })
    .unwrap_or_else(|| {
        let raw = item.unwrap();
        match k::lc_computed_long_value(row as u32, style.as_bytes()).unwrap() {
            1 => expand_parts(raw, WINDOW),
            2 => text(16, |dst| {
                k::lc_computed_browser(row as u32, true, &[], style.as_bytes(), dst).unwrap()
            }),
            _ => raw.to_owned(),
        }
    })
}
pub fn browser(values: &[Option<String>]) -> Vec<String> {
    let separate = || (0..72).map(|i| browser_value(values, i)).collect();
    let mut spans = Vec::new();
    let mut data = Vec::new();
    for value in values.iter().take(76) {
        if value
            .as_ref()
            .is_some_and(|s| s.len() > WINDOW - data.len())
        {
            return separate();
        }
        spans.push(data.len().try_into().unwrap());
        spans.push(
            value
                .as_ref()
                .map_or(u32::MAX, |v| v.len().try_into().unwrap()),
        );
        if let Some(v) = value {
            data.extend_from_slice(v.as_bytes());
        }
    }
    let mut ends = [0; 72];
    let bytes = page(512, |dst| {
        let n = k::lc_computed_browser_rows(&spans, &data, &mut ends, dst).unwrap();
        if n <= -1000 {
            let _ = &values[(-1000 - n) as usize];
        }
        n
    });
    match bytes {
        Some(bytes) => strings(bytes.as_bytes(), &ends),
        None => separate(),
    }
}
pub fn difference(label: &str, i: usize, row: usize, a: &str, b: &str) -> String {
    if i > u32::MAX as usize || label.len() + a.len() + b.len() + 96 > WINDOW {
        return wide_difference(label, i, row, a, b);
    }
    text(label.len() + a.len() + b.len() + 96, |dst| {
        k::lc_observe_disagreements(
            label.as_bytes(),
            i.try_into().unwrap(),
            row.try_into().unwrap(),
            a.as_bytes(),
            b.as_bytes(),
            dst,
        )
        .unwrap()
    })
}

fn strings(bytes: &[u8], ends: &[u32]) -> Vec<String> {
    let mut at = 0;
    ends.iter()
        .map(|&end| {
            let v = std::str::from_utf8(&bytes[at..end as usize])
                .unwrap()
                .to_owned();
            at = end as usize;
            v
        })
        .collect()
}

pub fn engine(style: &BoxStyle, text: &TextStyle) -> Vec<String> {
    render(style, text, None)
}
pub fn row(index: u32, style: &BoxStyle, text: &TextStyle) -> String {
    render(style, text, Some(index)).pop().unwrap()
}
fn render(style: &BoxStyle, text: &TextStyle, index: Option<u32>) -> Vec<String> {
    let separate = std::array::from_fn(|axis| large_grid(style, axis));
    let f = pack_selected(style, text, separate);
    if separate.contains(&true) {
        let rows = index.map_or(0..72, |i| i..i + 1);
        return rows
            .map(|row| {
                if (49..=52).contains(&row) && separate[(row - 49) as usize] {
                    let (list, repeat) = grid_source(style, (row - 49) as usize);
                    grid_parts(list, repeat)
                } else {
                    render_fields(&f, Some(row)).pop().unwrap()
                }
            })
            .collect();
    }
    render_fields(&f, index)
}
fn render_fields(f: &Fields, index: Option<u32>) -> Vec<String> {
    let mut stack = vec![0; f.data.len()];
    let mut ends = [0; 72];
    let mut buf = vec![0; 512];
    loop {
        let n = k::lc_computed_project(
            index.unwrap_or(u32::MAX),
            &f.data,
            f.ratio.as_bytes(),
            &mut stack,
            &mut ends,
            &mut buf,
        )
        .unwrap();
        match n {
            -1 => buf.resize(buf.len() * 2, 0),
            n if n <= -1000 => decimal_error(&f.data[(-1000 - n) as usize..]),
            -8 => panic!("index out of bounds: the len is 0 but the index is 0"),
            -9 => panic!("index out of bounds: the len is 1 but the index is 1"),
            n if index.is_some() => {
                return vec![
                    std::str::from_utf8(&buf[..usize::try_from(n).unwrap()])
                        .unwrap()
                        .to_owned(),
                ];
            }
            _ => return strings(&buf[..usize::try_from(n).unwrap()], &ends),
        }
    }
}

pub fn percentage(p: u16, binary: bool) -> BoxStyle {
    let mut v = [0; 4];
    assert_eq!(
        k::lc_computed_percentage(p.into(), binary, &mut v).unwrap(),
        4
    );
    let mut style = BoxStyle::default();
    style.size[0] = match v[0] {
        2 => LengthValue::Percent(f32::from_bits(v[1])),
        3 => {
            let decimal = text(32, |dst| {
                k::lc_computed_decimal(v[1], v[2], v[3] as i32, dst).unwrap()
            });
            LengthValue::AuthoredPercent(decimal.parse().unwrap())
        }
        _ => unreachable!(),
    };
    style
}

pub fn percentage_failures(write: fn(u16) -> BoxStyle, browser: &[(u16, String)]) -> Vec<String> {
    let row = k::lc_computed_width_row().unwrap() as usize;
    let mut failures = Vec::new();
    for (p, value) in browser {
        let style = write(*p);
        let width = length_words(style.size[0]);
        let debug = format!("{:?}", style.size[0]);
        let values = engine(&style, &TextStyle::default());
        let mut ends = [0; 2];
        // The width spelling is bounded. An entire first window already
        // distinguishes a longer browser value. The rest is verbatim.
        let first = large_page(value);
        let mut buf = vec![0; 256];
        loop {
            let count = k::lc_computed_percentage_failures(
                (*p).into(),
                &width,
                debug.as_bytes(),
                values[row].as_bytes(),
                first.as_bytes(),
                &mut ends,
                &mut buf,
            )
            .unwrap();
            if count == -1 {
                buf.resize(buf.len() * 2, 0);
                continue;
            }
            failures.extend(strings(&buf, &ends[..usize::try_from(count).unwrap()]));
            if first.len() != value.len() {
                failures.last_mut().unwrap().push_str(&value[first.len()..]);
            }
            break;
        }
    }
    failures
}
