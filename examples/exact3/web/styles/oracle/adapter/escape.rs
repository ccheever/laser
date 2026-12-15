use crate::webstyles_k as k;

fn web_string(mut room: usize, mut write: impl FnMut(&mut [u8]) -> i64) -> String {
    loop {
        let mut bytes = vec![0; room];
        match write(&mut bytes) {
            -1 => room = room.checked_mul(2).unwrap().max(32),
            n if n >= 0 => {
                assert!(n as usize <= room);
                bytes.truncate(n as usize);
                return String::from_utf8(bytes).unwrap();
            }
            n => panic!("invalid K input {n}"),
        }
    }
}

fn escaped(s: &str, tag: u32) -> String {
    web_string(s.len() + 2, |dst| {
        k::web_styles_html_css(s.as_bytes(), tag, dst).unwrap()
    })
}

pub(crate) fn html_css(css: &str, context: HtmlCss) -> Cow<'_, str> {
    Cow::Owned(escaped(css, context as u32))
}

fn quoted_css(value: &str) -> String {
    escaped(value, 2)
}
