use super::{ca::*, emit, footprints, suggestions, Doc};
use contract_syntax::*;
use std::collections::BTreeSet;

fn locality(text: &str) {
    footprints::local(
        &ProgramFootprints::default(),
        &BTreeSet::from([text.into()]),
    );
}

pub fn cases() {
    for s in [
        "\u{a0}", "¡", "¢", "x\u{ad}", "x®", "x¯", "\u{36f}", "Ͱ", "\u{371}",
    ] {
        locality(s);
        suggestions::quoted(s);
    }
    // Find boundaries from the pinned Rust formatter independently of
    // the K range table. Exercise the lookup through actual diagnostics.
    let mut batch = String::new();
    let mut prev = None;
    for ch in (128..=0x10ffff).filter_map(char::from_u32) {
        let escaped = ch.escape_debug().next() == Some('\\');
        if let Some((before, was_escaped)) = prev {
            if escaped != was_escaped {
                batch.push(before);
                batch.push(ch);
                if batch.len() >= 640 {
                    locality(&batch);
                    batch.clear();
                }
            }
        }
        prev = Some((ch, escaped));
    }
    if !batch.is_empty() {
        locality(&batch);
    }

    for (decl, url, permitted) in [
        ("https://a.com:4", "https://a.com:443/x", false),
        ("http://h:8", "http://h:80", false),
        ("https://a.com", "https://a.com:443/x", true),
        ("http://h:80", "http://h:80", true),
        ("http://h:8", "http://h:8/x", true),
        ("http://h:8", "http://h:9/x", false),
        ("http://h", "http://h:8/x", false),
        ("http://h:80", "http://h:8080/x", false),
    ] {
        let file = parse(&format!("app App uses [http(\"{decl}\")]\nsource s() as shape number\n  url \"{url}\"\ncomponent App\n  view\n    text \"ok\"\n")).unwrap();
        let ck = contract_types::check(&file, |_| false).unwrap();
        let doc = Doc::checked(&ck);
        let errors = check_all(&ck).err().unwrap_or_default();
        assert_eq!(errors.is_empty(), permitted, "{errors:?}");
        if !permitted {
            assert_eq!(errors[0].id, "analyze-undeclared-capability");
        }
        emit(7, &doc, errors);
        emit(8, &doc, check(&ck).err().into_iter().collect());
        emit(5, &Doc::expanded(ck.file, &ck.expanded), warnings(&ck));
    }
}

// Distinct unresolved paths must retain call order. Empty names in a
// diagnostic are text, whereas a write chain needs a membership marker.
pub fn cycles() {
    let f = parse("component App\n  state n = 0\n  action go\n    n = 1\n  action next\n    n = 2\n  view\n    text n\n").unwrap();
    let mut e = expand(&f).unwrap();
    let span = e.root.span;
    let call = |name: &str| Stmt::Command {
        name: name.into(),
        args: vec![],
        span,
    };
    for name in ["go", ""] {
        e.root.actions[0].name = name.into();
        e.root.actions[0].body = vec![call(name), call("next")];
        e.root.actions[1].body = vec![call(name)];
        let fp = footprints::table(&f, &e);
        assert_eq!(fp.actions[name].unresolved.len(), 2);
        assert_ne!(
            fp.actions[name].unresolved[0],
            fp.actions[name].unresolved[1]
        );
    }
}
