use crate::lc as k;

pub fn names() -> Vec<&'static str> {
    static NAMES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    NAMES
        .get_or_init(|| {
            (0..k::lc_computed_count().unwrap())
                .map(|i| text(32, |dst| k::lc_computed_names(i, dst).unwrap()))
                .collect()
        })
        .iter()
        .map(String::as_str)
        .collect()
}

fn text(mut capacity: usize, mut call: impl FnMut(&mut [u8]) -> i64) -> String {
    loop {
        let mut buf = vec![0; capacity];
        match call(&mut buf) {
            -1 => capacity = grow(capacity),
            -2 => panic!("balanced repeat()"),
            -3 => panic!("repeat(count, tracks)"),
            -4 => panic!("capacity overflow"),
            n => {
                buf.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(buf).unwrap();
            }
        }
    }
}
pub fn expand(s: &str) -> String {
    text(32 + s.len(), |dst| {
        k::lc_computed_expand_repeats(s.as_bytes(), dst).unwrap()
    })
}
pub fn agree(a: &str, b: &str) -> bool {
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
    text(32 + item.unwrap_or_default().len(), |dst| {
        k::lc_computed_browser(
            row as u32,
            item.is_some(),
            item.unwrap_or_default().as_bytes(),
            style.as_bytes(),
            dst,
        )
        .unwrap()
    })
}
pub fn browser(values: &[Option<String>]) -> Vec<String> {
    let mut spans = Vec::new();
    let mut data = Vec::new();
    for value in values.iter().take(76) {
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
    let bytes = text(512, |dst| {
        let n = k::lc_computed_browser_rows(&spans, &data, &mut ends, dst).unwrap();
        if n <= -1000 {
            let _ = &values[(-1000 - n) as usize];
        }
        n
    });
    strings(bytes.as_bytes(), &ends)
}
pub fn difference(label: &str, i: usize, row: usize, a: &str, b: &str) -> String {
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

fn grow(n: usize) -> usize {
    let next = n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next > n, "capacity overflow");
    next
}

pub fn engine(style: &BoxStyle, text: &TextStyle) -> Vec<String> {
    render(style, text, None)
}
pub fn row(index: u32, style: &BoxStyle, text: &TextStyle) -> String {
    render(style, text, Some(index)).pop().unwrap()
}
fn render(style: &BoxStyle, text: &TextStyle, index: Option<u32>) -> Vec<String> {
    let f = pack(style, text);
    let mut stack = vec![0; f.data.len()];
    let mut ends = [0; 72];
    let mut buf = vec![0; 512];
    loop {
        let n = if let Some(i) = index {
            k::lc_computed_row(
                i,
                &f.boxes,
                &f.text,
                &f.data,
                f.ratio.as_bytes(),
                &mut stack,
                &mut buf,
            )
            .unwrap()
        } else {
            k::lc_computed_engine(
                &f.boxes,
                &f.text,
                &f.data,
                f.ratio.as_bytes(),
                &mut stack,
                &mut ends,
                &mut buf,
            )
            .unwrap()
        };
        match n {
            -1 => buf.resize(grow(buf.len()), 0),
            n if n <= -1000 => {
                let v = &f.data[(-1000 - n) as usize..];
                panic!("no decimal states the percentage AuthoredPercentage {{ coeff_lo: {}, coeff_hi: {}, exponent: {} }}",v[1],v[2],v[3] as i32);
            }
            -8 => panic!("index out of bounds: the len is 0 but the index is 0"),
            -9 => panic!("index out of bounds: the len is 1 but the index is 1"),
            n if index.is_some() => {
                return vec![std::str::from_utf8(&buf[..usize::try_from(n).unwrap()])
                    .unwrap()
                    .to_owned()]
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
        3 if v[1] == 0 => LengthValue::AuthoredPercent("0".parse().unwrap()),
        3 => LengthValue::AuthoredPercent(format!("{}e{}", v[1], v[3] as i32 + 2).parse().unwrap()),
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
        let mut buf = vec![0; 256];
        loop {
            let count = k::lc_computed_percentage_failures(
                (*p).into(),
                &width,
                debug.as_bytes(),
                values[row].as_bytes(),
                value.as_bytes(),
                &mut ends,
                &mut buf,
            )
            .unwrap();
            if count == -1 {
                buf.resize(grow(buf.len()), 0);
                continue;
            }
            failures.extend(strings(&buf, &ends[..usize::try_from(count).unwrap()]));
            break;
        }
    }
    failures
}
