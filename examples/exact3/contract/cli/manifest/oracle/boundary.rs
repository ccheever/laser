// Feed the original translation to a recorder at Regex::new. This compares
// compiler inputs and their order. The regex library remains a separate edge.
mod regex {
    pub type Error = ();
    pub struct Regex(pub String);
    impl Regex {
        pub fn new(s: &str) -> Result<Self, Error> {
            Ok(Self(s.to_string()))
        }
    }
}
struct Pattern {
    positive: regex::Regex,
    forbidden: Vec<regex::Regex>,
}
include!("pattern_reference.rs");
mod publication {
    include!("abi/publication.rs");
}
mod expression {
    include!("abi/expression.rs");
}
mod directory {
    include!("abi/directory.rs");
}
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

mod manifest_k {
    pub mod headers {
        include!("abi/headers.rs");
    }
}
use contract_syntax::{SourceWord, Span};
include!("header_adapter.rs");

fn main() {
    let source = r#"type S = {
  n: number,
}
source s(x: number) -> S:
  url "https://a.test"
  header "X" "example"
component App
  view
    text "app"
"#;
    let mut decl = contract_syntax::parse(source).unwrap().sources.remove(0);
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut state = 0x9e3779b9u32;
    let mut bytes = [0u8; 1024];
    let mut output = [0u8; 1024];
    let mut ends = [0u32; 64];
    let mut ids = [0u32; 64];
    let mut scratch = [0u32; 64];
    let mut checked = 0;
    for i in 0..count {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag = state as u8;
        let mut raw = state.to_le_bytes().to_vec();
        raw.extend_from_slice([&b"/"[..], b"/abc", b"/\xe2\x82", b"/\xf4\x8f\xbf\xbf"][i % 4]);
        let path = Path::new(OsStr::from_bytes(&raw));
        let displayed = path.display().to_string();
        let n = publication::cli_manifest_display(&raw, &mut output).unwrap();
        assert_eq!(
            &output[..n as usize],
            displayed.as_bytes(),
            "display {raw:?}"
        );
        let mut fields = Vec::new();
        let mut errors = Vec::new();
        let mut offsets = Vec::new();
        for j in 0..(state >> 9) % 5 {
            let pointer = format!("/{state}/{}", char::from(tag));
            let remedy = format!("fix {j}\n{}", char::from(tag));
            fields.extend_from_slice(pointer.as_bytes());
            offsets.push(fields.len() as u32);
            fields.extend_from_slice(remedy.as_bytes());
            offsets.push(fields.len() as u32);
            errors.push(Issue {
                file: path,
                pointer,
                remedy,
            });
        }
        let expected = reference(errors);
        let n = publication::cli_manifest_finish(&raw, &fields, &offsets, &mut output).unwrap();
        assert_eq!(
            &output[..n as usize],
            expected.as_bytes(),
            "report {raw:?} {fields:?}"
        );
        let reason = format!("OS error {state} {}", char::from(tag));
        let wanted = format!("Read or repair the manifest: {reason}");
        let n = publication::cli_manifest_io(reason.as_bytes(), &mut output).unwrap();
        assert_eq!(&output[..n as usize], wanted.as_bytes(), "read {reason:?}");
        let tail = match (state >> 8) % 10 {
            0 => format!(r"\u{:04x}", state >> 16),
            1 => format!(r"\\u{:04x}", state >> 16),
            2 => r"(?![\s\S])".into(),
            3 => r"(?![\)](a))".into(),
            4 => r"(?!foo(?![\s\S]))".into(),
            5 => r"\u123".into(),
            6 => r"(?![a-z]*)".into(),
            7 => r"(?!((".into(),
            8 => r"\uabcd\uABC0".into(),
            _ => String::new(),
        };
        let prefix = ["", "^", "^(?!x)", "^(?!(?:a))(?!b)", "\\", "^\\u0Af1"][i % 6];
        let pattern = format!(
            "{prefix}{tail}{}{}{}",
            char::from(tag),
            state,
            "\\".repeat(i % 4)
        );
        let expected = pattern_regex(&pattern).unwrap();
        let n = expression::cli_manifest_expressions(
            pattern.as_bytes(),
            &mut bytes,
            &mut ends,
            &mut output,
        )
        .unwrap();
        assert_eq!(
            n as usize,
            expected.forbidden.len() + 1,
            "pattern {pattern:?}"
        );
        let mut start = 0;
        for (j, want) in expected
            .forbidden
            .into_iter()
            .chain([expected.positive])
            .enumerate()
        {
            let end = ends[j] as usize;
            assert_eq!(
                &output[start..end],
                want.0.as_bytes(),
                "pattern {pattern:?}"
            );
            start = end;
        }
        let mut data = Vec::new();
        let mut names = Vec::new();
        let m = (state >> 20) as usize % 13;
        for j in 0..m {
            let mut s = state.rotate_right((j * 5) as u32).to_le_bytes().to_vec();
            if j % 4 == 0 {
                s = vec![tag];
            }
            data.extend_from_slice(&s);
            ends[j] = data.len() as u32;
            names.push((s, j as u32));
        }
        names.sort();
        let n =
            directory::cli_manifest_directory(&data, &ends[..m], &mut ids, &mut scratch).unwrap();
        assert_eq!(n, m as i64, "directory {data:?}");
        for (j, pair) in names.iter().enumerate() {
            assert_eq!(ids[j], pair.1, "order {data:?}");
        }
        let secret = format!("{{secret:s{state}}}");
        let mut word = format!(
            "{}{secret}{}",
            char::from(tag),
            ["{secret:b}", "}", "{", "{param}", "{secret:}", ""][i % 6]
        );
        if i % 7 == 0 {
            word.push_str(&secret);
        }
        decl.lines[1].words[1] = match i % 5 {
            0 => SourceWord::Number(word),
            1 => SourceWord::Bare(word),
            _ => SourceWord::Quoted(word),
        };
        let expected = contract_lower::header_secrets(&decl).collect::<Vec<_>>();
        assert_eq!(headers(&decl), expected, "header {:?}", decl.lines[1]);
        tables(tag, state, i);
        checked += 1;
    }
    println!(
        "{checked} path displays, {checked} diagnostic batches, {checked} read errors, {checked} patterns, {checked} directory listings, {checked} header scans, {checked} tables"
    );
}

mod api {
    include!("abi/entries.rs");
}
include!("table_reference.rs");

fn tables(tag: u8, state: u32, i: usize) {
    use serde_json::json;
    let raw = match i % 7 {
        0 => format!(r#"{{"k":"v{state}"}}"#).into_bytes(),
        1 => format!(r#"{{"a":{state}}}"#).into_bytes(),
        2 => vec![tag],
        3 => [b"{\"key\":\"".as_slice(), &[tag], b"\"}"].concat(),
        4 => format!(r#"{{"k":"first","k":"v{state}"}}"#).into_bytes(),
        5 => format!("[{state},\n]").into_bytes(),
        _ => format!(r#"{{"key":"\u{:04x}"}}"#, state >> 16).into_bytes(),
    };
    let encoded = json!({"hex":raw.iter().map(|b|format!("{b:02x}")).collect::<String>()});
    let source = json!({"files":[["en.json",encoded]]}).to_string();
    let mut b = [0; 512];
    let mut d = [0; 1024];
    let n = api::cli_manifest_tables(source.as_bytes(), &mut b, &mut d).unwrap();
    let wanted = match flat_table(&raw) {
        Ok(values) => {
            let errors = values
                .iter()
                .filter_map(|(key, value)| {
                    let reason = exact_plan::strings::validate_message(value).err()?;
                    Some(json!([
                        "strings-message",
                        0,
                        format!("\"{key}\": {reason}")
                    ]))
                })
                .collect::<Vec<_>>();
            if errors.is_empty() {
                json!(["en",{"en":values}]).to_string()
            } else {
                format!("!{}", json!(errors))
            }
        }
        Err(e) => format!(
            "!{}",
            json!([
                ["strings-table", 0, e],
                [
                    "strings-base-missing",
                    "en.json",
                    base_missing("en", false, std::iter::empty())
                ]
            ])
        ),
    };
    assert!(
        n == wanted.len() as i64 && d[..n as usize] == *wanted.as_bytes(),
        "table {i}: bytes {raw:?}, Rust {wanted}, K {n} {}",
        String::from_utf8_lossy(&d[..n.clamp(0, 512) as usize])
    );
}
