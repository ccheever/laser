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
            -1 => capacity = capacity.checked_mul(2).expect("capacity overflow"),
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
    let result = k::lc_computed_agree(a.as_bytes(), b.as_bytes()).unwrap();
    result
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
