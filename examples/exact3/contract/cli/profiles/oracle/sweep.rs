// Generate typed inputs without parsing a million identical source skeletons.
// Compare exact diagnostic rows using the original private profile modules.
use contract::{CompileError, Manifest};
use contract_syntax::{Expr, Node, Span};
#[path = "abi/profiles.rs"]
mod k;
mod orientationlock;
mod picker;
mod terminal;
mod view;
mod snapshot {
    use super::*;
    use contract::snapshot::admits;
    include!("refusal.rs");
    pub mod values;
}
use view::View;
include!("result.rs");

fn verify(n: i64, dst: &[u8], expected: &[u8], s: &str) {
    assert_eq!(n, expected.len() as i64, "{s:?}");
    assert_eq!(&dst[..n as usize], expected, "{s:?}");
}

fn main() {
    let mut doc = contract_syntax::parse("component A\n  view\n    column\n").unwrap();
    let mut lock =
        contract_syntax::parse("component A\n  view\n    column orientationlock=\"portrait\"\n")
            .unwrap();
    let mut pick =
        contract_syntax::parse("component A\n  view\n    input type=\"file\" accept=\".jpg\"\n")
            .unwrap();
    let mut m = Manifest {
        json: serde_json::json!({"orientation":"portrait","file_handlers":[{"accept":{"Text/Plain":[".jpg"]}}]}),
        ..Default::default()
    };
    let mut seed = 0x1133029u32;
    let mut dst = [0u8; 2048];
    let mut names = [0u8; 512];
    let mut scratch = [0u32; 256];
    let mut invalid = 0;
    let tags = [
        "dialog", "popover", "canvas", "audio", "video", "iframe", "svg", "picture", "view",
        "image", "input", "link", "button", "scroll", "hr", "time",
    ];
    let words = [
        "portrait-secondary",
        "portrait",
        "landscape",
        "landscape-primary",
        "natural",
        "any",
        "none",
        "current",
        "landscape-secondary",
        "portrait-primary",
        "",
    ];
    let tokens = [
        ".JPG",
        "Text/PLAIN",
        "image/png",
        "video/",
        "*/*",
        "",
        "image/a+B_3.4",
        "video/*",
        "image/a!",
        "audio/wav",
        "\u{2003}",
    ];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let num = seed as usize;
        let mut text = String::new();
        if num % 3 == 0 {
            text.push_str(tags[(num >> 8) % tags.len()]);
        } else {
            for j in 0..((num >> 14) % 9) {
                text.push(
                    char::from_u32((num.rotate_left(j as u32) % 0x110000) as u32).unwrap_or(' '),
                );
            }
        }
        let prefix = [
            "",
            ":hover ",
            ":checked :disabled ",
            ":other ",
            ":focus-visible ",
        ][num % 5];
        let name = format!("{prefix}{text}");
        assert_eq!(
            k::cli_watch_plain(name.as_bytes()).unwrap() as usize,
            view::plain_index(&name)
        );
        use std::os::unix::ffi::OsStrExt;
        let raw = seed.to_le_bytes();
        let app = std::path::Path::new(std::ffi::OsStr::from_bytes(&raw[..num % 5]));
        let source = format!("{}{text}", ["", "/", "./", "../", "a//"][(num >> 16) % 5]);
        let path = app.join(&source);
        let mut paths = view::size(path.as_os_str().len()).to_le_bytes().to_vec();
        paths.extend_from_slice(path.as_os_str().as_bytes());
        paths.extend_from_slice(app.join("app.json").as_os_str().as_bytes());
        verify(
            k::cli_watch_paths(app.as_os_str().as_bytes(), source.as_bytes(), &mut dst).unwrap(),
            &dst,
            &paths,
            &source,
        );
        let Node::Element { tag, .. } = &mut doc.components[0].view[0] else {
            unreachable!()
        };
        tag.clone_from(&text);
        let mut v = View::file(&doc, 3);
        verify(
            k::cli_terminal_check(&v.data, &mut dst).unwrap(),
            &dst,
            &result(&v, terminal::check(&doc)),
            &text,
        );
        let checked = contract::watch::check(&doc);
        if let Err(errors) = &checked {
            for error in errors {
                let pass = ["watch", "lower", "snapshot", "watch"]
                    [k::cli_watch_origin(&v.data, error.id.as_bytes()).unwrap() as usize];
                assert_eq!(pass, error.pass);
            }
        }
        let watch = result(&v, checked);
        verify(
            k::cli_watch_check(&v.data, &mut dst).unwrap(),
            &dst,
            &watch,
            &text,
        );
        verify(
            k::cli_compile_loaded_watch(&v.data, b"A", b"watch.contract", &mut dst).unwrap(),
            &dst,
            &watch,
            &text,
        );
        if !text.is_empty() && num % 7 == 0 {
            *v.data.last_mut().unwrap() = 0xff;
            assert_eq!(k::cli_terminal_check(&v.data, &mut dst).unwrap(), -2);
            assert_eq!(k::cli_watch_check(&v.data, &mut dst).unwrap(), -2);
            assert_eq!(
                k::cli_compile_loaded_watch(&v.data, b"A", b"a", &mut dst).unwrap(),
                -2
            );
            assert_eq!(k::cli_check_manifest(&v.data, b"", &mut dst).unwrap(), -2);
            assert_eq!(k::cli_handled(&v.data, &mut names).unwrap(), -2);
            assert_eq!(
                k::cli_picker_check_manifest(&v.data, &[], &[], &mut scratch, &mut dst).unwrap(),
                -2
            );
            assert_eq!(k::cli_watch_plain(&v.data).unwrap(), u32::MAX);
            assert_eq!(k::cli_watch_paths(&raw, &v.data, &mut dst).unwrap(), -2);
            invalid += 1;
        }
        let Node::Element { tag, attrs, .. } = &mut lock.components[0].view[0] else {
            unreachable!()
        };
        tag.clone_from(&text);
        let Expr::Str(value, _) = &mut attrs[0].value else {
            unreachable!()
        };
        value.clear();
        value.push_str(words[(num >> 10) % words.len()]);
        let manifest = words[(num >> 20) % words.len()];
        m.json["orientation"] = manifest.into();
        let v = View::file(&lock, 1);
        verify(
            k::cli_check_manifest(&v.data, manifest.as_bytes(), &mut dst).unwrap(),
            &dst,
            &result(&v, orientationlock::check_manifest(&lock, &m)),
            &text,
        );

        let Node::Element { attrs, .. } = &mut pick.components[0].view[0] else {
            unreachable!()
        };
        let Expr::Str(value, _) = &mut attrs[1].value else {
            unreachable!()
        };
        *value = format!(
            "{}, {},{}",
            tokens[num % tokens.len()],
            tokens[(num >> 12) % tokens.len()],
            text
        );
        m.json["file_handlers"][0]["accept"]["Text/Plain"][0] = if num % 2 == 0 {
            ".Jpg".into()
        } else {
            text.clone().into()
        };
        let manifest = View::manifest(&m);
        let mut want = vec![];
        for name in contract::picker::handled(&m) {
            want.extend(view::size(name.len()).to_le_bytes());
            want.extend(name.as_bytes());
        }
        verify(
            k::cli_handled(&manifest, &mut names).unwrap(),
            &names,
            &want,
            &text,
        );
        let v = View::file(&pick, 2);
        let n = k::cli_picker_check_manifest(
            &v.data,
            &manifest,
            &names[..want.len()],
            &mut scratch,
            &mut dst,
        )
        .unwrap();
        verify(
            n,
            &dst,
            &result(&v, picker::check_manifest(&pick, &m)),
            &text,
        );
        if i == 999_999 {
            println!("seed 1133029 per_entry {} invalid {}", i + 1, invalid);
        }
    }
}
