use std::borrow::Cow;
use std::hint::black_box;

mod k {
    include!(env!("BINDINGS"));
}
mod original {
    use super::*;
    include!(env!("REFERENCE"));
    pub(super) fn quote(s: &str) -> String {
        quoted_css(s)
    }
}
use original::{escape, html_css, quote as quoted_css, HtmlCss};

fn write_css(text: &[u8], tag: u32) -> Result<String, i64> {
    let mut dst = vec![0; text.len() * 6 + 2];
    let len = k::web_styles_html_css(text, tag, &mut dst).unwrap();
    if len < 0 {
        return Err(len);
    }
    dst.truncate(len as usize);
    Ok(String::from_utf8(dst).unwrap())
}

fn main() {
    if let Some(implementation) = std::env::args().nth(1) {
        let s = "color:red;content:\"<em>Été & '雪'</em>\";";
        let start = std::time::Instant::now();
        let mut bytes = 0;
        for _ in 0..80000 {
            let input = black_box(s.as_bytes());
            let out = if implementation == "k" {
                write_css(input, 0).unwrap()
            } else {
                html_css(std::str::from_utf8(input).unwrap(), HtmlCss::Attribute).into_owned()
            };
            bytes += black_box(out).len();
        }
        println!("{} {}", start.elapsed().as_nanos(), bytes);
        return;
    }
    let mut seed = 0x1234abcdu32;
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut data = Vec::new();
        for _ in 0..i % 33 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let b = seed.to_be_bytes()[0];
            if b < 128 || i % 17 == 0 {
                data.push(b)
            } else {
                data.extend_from_slice(
                    ["<", ">", "&", "\\", "\"", "'", "雪", "😀"][b as usize % 8].as_bytes(),
                );
            }
        }
        for kind in 0..3 {
            let want = std::str::from_utf8(&data)
                .map(|s| match kind {
                    0 => html_css(s, HtmlCss::Attribute).into_owned(),
                    1 => html_css(s, HtmlCss::StyleElement).into_owned(),
                    _ => quoted_css(s),
                })
                .map_err(|_| -2);
            assert_eq!(write_css(&data, kind), want, "{kind} {data:?}");
            count += 1;
        }
    }
    println!("{count}");
}
