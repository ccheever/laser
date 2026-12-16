#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::Span;
use exact_session::edit::Refusal;
#[cfg(not(adapted))]
use exact_session::edit::{compile_refusal, input_refusal};
use serde_json::json;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
#[cfg(adapted)]
include!("failure_projection.rs");

fn bytes(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}

fn diagnostic(app: &Path, err: contract::CompileError) {
    for host in [Some("web"), None] {
        let refusal = compile_refusal(err.clone(), app, host);
        let Refusal::Compile(note) = refusal else {
            panic!()
        };
        let root = app.canonicalize().unwrap_or_else(|_| app.to_owned());
        let related: Vec<_> = err
            .related
            .iter()
            .map(|r| r.file.as_deref().map(bytes))
            .collect();
        println!(
            "{}",
            json!([
                "compile",
                bytes(app),
                bytes(&root),
                host,
                err.id,
                err.message,
                err.file.as_deref().map(bytes),
                related,
                note
            ])
        );
    }
}

pub fn cases() {
    let app = Path::new("/missing-ses/app");
    for (base, raw) in [
        (app, &b"/missing-ses/app/a/b"[..]),
        (app, b"/missing-ses/app"),
        (app, b"/missing-ses/./app//./a//b/./"),
        (app, b"/missing-ses/apple"),
        (Path::new("/missing-ses/app/./"), b"/missing-ses/"),
        (app, b"/"),
        (app, b"/missing-ses"),
        (app, b"/other//./x/../y/"),
        (app, b"/missing-ses/app/\xff/\xe2\x82"),
        (app, b"./a//b/."),
        (app, b""),
        (Path::new("/../"), b"/inside"),
        (Path::new("missing-ses/app"), b"/outside/./dir"),
        (Path::new(""), b"/absolute"),
    ] {
        let path = Path::new(OsStr::from_bytes(raw));
        let root = base.canonicalize().unwrap_or_else(|_| base.to_owned());
        let why = "missing: Ω";
        for host in [Some("web"), None] {
            let Refusal::Compile(note) = input_refusal(base, host, path, why) else {
                panic!()
            };
            println!(
                "{}",
                json!(["input", bytes(base), bytes(&root), host, raw, why, note])
            );
        }
    }
    let syntax =
        contract::compile("component App\n  view\n    text \"A\" opacity=\"20px\"\n").unwrap_err();
    diagnostic(app, syntax);
    let at = Span::point(1, 1);
    let main = Some("app.contract");
    for (id, message, file, targets) in [
        (
            "contract-use-unreadable",
            "use: /missing-ses/app/foo: reason",
            main,
            vec![None, Some("badges/child.contract"), Some("wrong")],
        ),
        (
            "contract-use-unreadable",
            "use: file: reason",
            None,
            vec![Some("")],
        ),
        ("contract-unreadable", "no delimiter", main, vec![None]),
        (
            "contract-unreadable",
            "/missing-ses/app/child: reason",
            None,
            vec![],
        ),
        (
            "contract-unreadable",
            "prefix: /tmp: /missing-ses/app/child: reason",
            main,
            vec![],
        ),
        ("contract-unreadable", "relative: reason", None, vec![]),
        ("contract-unreadable", "relative: reason", main, vec![]),
        ("contract-unreadable", "no delimiter", None, vec![Some("a")]),
        (
            "forma-unreadable",
            "reading `theme`: bad `input`: failure",
            Some("design.forma"),
            vec![],
        ),
        ("forma-unreadable", "bad", main, vec![]),
        ("forma-unreadable", "`: ", main, vec![]),
        ("forma-unreadable", "bad", None, vec![]),
        (
            "lower-font-unreadable",
            "font `type/é` \t\u{2003}is unreadable: unavailable",
            None,
            vec![],
        ),
        ("lower-font-unreadable", "font `a` unreadable", None, vec![]),
        ("lower-font-unreadable", "font `oops", main, vec![]),
        ("lower-font-unreadable", "no quotes", main, vec![]),
        (
            "lower-flex-basis",
            "keep: all repairs",
            main,
            vec![Some("unused")],
        ),
    ] {
        diagnostic(
            app,
            contract::CompileError {
                pass: "test",
                id: id.into(),
                message: message.into(),
                span: at,
                file: file.map(|p| Path::new(p).into()),
                related: targets
                    .into_iter()
                    .map(|path| contract::RelatedLocation {
                        file: path.map(Into::into),
                        span: at,
                        note: String::new(),
                    })
                    .collect(),
            },
        );
    }
}
