use super::{vector, wire::*};
use exact_plan::i18n::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

fn message(s: &str, locale: &str, value: Option<&str>, limit: usize) {
    let c = match compile_message(s) {
        Ok(c) => c,
        Err(e) => {
            vector(14, &input(s), &[&[0][..], e.as_bytes()].concat());
            return;
        }
    };
    let x = compiled(&c);
    vector(14, &input(s), &x);
    evaluate(&c, locale, value, limit)
}
fn evaluate(c: &CompiledMessage, locale: &str, value: Option<&str>, limit: usize) {
    let mut x = compiled(c);
    let mut set = vec![];
    names(&mut set, c.referenced_placeholders().iter());
    vector(15, &x, &set);
    string(&mut x, locale);
    x.extend((limit as u64).to_le_bytes());
    let calls = RefCell::new(vec![]);
    let answer = c.evaluate(
        locale,
        |name| {
            let v = if name == "name" { Some("Ada") } else { value };
            calls.borrow_mut().push((name.to_string(), v));
            v
        },
        limit,
    );
    // Ask Rust which arm it chose without implementing its selection rules.
    // Unique literal patterns make that decision observable even on a refusal
    // inside the real pattern or when multiple arms render identically.
    let mut probe = c.clone();
    let pattern = match (&mut probe, c) {
        (CompiledMessage::Simple(s), _) => Some(s.as_str()),
        (
            CompiledMessage::Match { variants, .. },
            CompiledMessage::Match {
                variants: original, ..
            },
        ) => {
            for (i, arm) in variants.iter_mut().enumerate() {
                arm.pattern = i.to_string();
            }
            let (name, reply) = calls.borrow()[0].clone();
            vector(26, &x, &[&[2][..], name.as_bytes()].concat());
            probe
                .evaluate(locale, |_| reply, usize::MAX)
                .map(|i| original[i.parse::<usize>().unwrap()].pattern.as_str())
        }
        _ => unreachable!(),
    };
    let mut selection = vec![pattern.is_some() as u8];
    if let Some(raw) = pattern {
        selection.extend(raw.as_bytes());
    }
    if matches!(c, CompiledMessage::Simple(_)) {
        vector(26, &x, &selection);
    }
    for (i, (name, v)) in calls.into_inner().into_iter().enumerate() {
        vector(16, &x, &[&[2][..], name.as_bytes()].concat());
        x.push(v.is_some() as u8);
        if let Some(v) = v {
            string(&mut x, v)
        }
        if i == 0 && matches!(c, CompiledMessage::Match { .. }) {
            vector(26, &x, &selection);
        }
    }
    let mut y = vec![answer.is_some() as u8];
    if let Some(s) = answer {
        y.extend(s.as_bytes())
    }
    vector(16, &x, &y)
}

fn catalog(
    base: &str,
    t: &BTreeMap<String, BTreeMap<String, String>>,
    r: &BTreeSet<String>,
    ax: &BTreeSet<String>,
) {
    use CatalogIssue::*;
    let mut v = vec![];
    for issue in audit_locale_catalogs(base, t, r, ax) {
        let (kind, l, k) = match &issue {
            MissingKey { locale, key } => (0, locale, key),
            UnusedKey { locale, key } => (1, locale, key),
            InvalidMessage { locale, key, .. } => (2, locale, key),
            PlaceholderMismatch { locale, key, .. } => (3, locale, key),
            UntranslatedAxLabel { locale, key } => (4, locale, key),
        };
        v.push(kind);
        string(&mut v, l);
        string(&mut v, k);
        match issue {
            InvalidMessage { error, .. } => string(&mut v, &error),
            PlaceholderMismatch {
                expected, found, ..
            } => {
                names(&mut v, expected.iter());
                names(&mut v, found.iter())
            }
            _ => {}
        }
    }
    vector(17, &audit(base, t, r, ax), &v)
}
pub fn harvest() {
    for l in [
        "ar", "RU-ru", "uk_ua", "fr", "ja", "zh", "ko", "vi", "th", "id", "ms", "pt", "en", "ara",
        "",
    ] {
        for n in [
            i64::MIN,
            -12,
            -1,
            0,
            1,
            2,
            3,
            5,
            10,
            11,
            14,
            15,
            21,
            22,
            100,
            101,
            111,
            i64::MAX,
        ] {
            let mut x = input(l);
            x.extend(n.to_le_bytes());
            vector(10, &x, &[plural_category(l, n) as u8]);
        }
    }
    let mut words = vec![];
    for s in ["zero", "one", "two", "few", "many", "other", "One", "x", ""] {
        let c = PluralCategory::parse(s);
        vector(11, &input(s), &[c.map_or(255, |c| c as u8)]);
        if let Some(c) = c {
            words.extend_from_slice(c.as_str().as_bytes());
            vector(12, &[c as u8], c.as_str().as_bytes())
        }
    }
    vector(24, &[], &words);
    for s in [
        "Save {count} items",
        "x\u{80}",
        "",
        "aAeEiIoOuU",
        "é日🕊",
        "{a{e}i}",
        "{unclosed",
        "\\{ab}",
        "hi {$x} {name}",
    ] {
        vector(13, &input(s), pseudo_localize(s).as_bytes())
    }
    let ar=".input {$count :number}\n.match $count\nzero {{لا توجد عناصر}}\none {{عنصر واحد}}\ntwo {{عنصران}}\nfew {{{$count} عناصر}}\nmany {{{$count} عنصرًا}}\n* {{{$count} عنصر}}";
    for v in ["0", "1", "2", "5", "15", "100"] {
        message(ar, "ar", Some(v), 256)
    }
    let en = ".input {$count :number}\n.match $count\none {{1 item}}\n* {{{count} items}}";
    for (l, v) in [("en-US", "1"), ("en-US", "4"), ("ja", "1")] {
        message(en, l, Some(v), 64)
    }
    for v in [Some("admin"), Some(" admin "), None] {
        message(
            ".match $role\nadmin {{Administrator {name}}}\n* {{Member {name}}}",
            "en",
            v,
            64,
        )
    }
    for s in [
        ".match $role\nadmin {{Admin}}",
        ".input {$n :number}\n.match $n\nseveral {{Nope}}\n* {{Other}}",
        ".match $role\nadmin {{A}}\nadmin {{B}}\n* {{C}}",
        ".wrong",
        ".input {}",
        ".input {",
        ".input }",
        ".input x}",
        ".input {x",
        ".input {$n :number",
        ".input $n :number}",
        ".input { $ :number }",
        ".input {$n :number :x}",
        ".input {$n :number}\n.match x\nnot-an-arm",
        ".input {$n :number}\n.match $k\nnot-an-arm",
        ".input {$n :number}\n.match $n\nbad {{}}}\n* {{ok}}",
        ".match",
        ".match $",
        ".match x\n* {{y}}",
        ".match $x\n{{no key}}",
        ".match $x\nfoo bar {{x",
        ".match $x\nfoo {{x}}\nfoo {{}}}",
        ".match $x\n* {{x}}\n* {{bad",
        ".match $x\n* {{x}}\nx {{y}}",
        ".match $x\na {{}}\n* {{}}",
        ".match $x\n* {{{x} {x} {a}}}",
        ".input {$n :number}\n.match $n\n-9223372036854775809 {{bad}}\n* {{}}",
        ".input $a",
        ".input {a}",
        ".input {$foo :date}",
        ".input {$foo :number}",
        ".input {$foo :number}\n.match $b",
        ".match $a $b",
        ".match $a\nno",
        ".match $a\nx {{",
        ".match $a\nx y {{A}}",
        ".match $a\n* {{bad {}}",
        ".match $a\n* {{x}}\n* {{y}}",
        ".input {$n :number}\n.match $n\n9223372036854775808 {{bad}}\n* {{}}",
        " \n hi {name} {z} {z} {a}  ",
        "",
        "{bad@}",
        ".match $a\n* {{}}",
    ] {
        message(s, "en", None, 7)
    }
    let exact=" .input {$n :number}\r\n.match $n\n\n * {{default}}\n one {{category}}\n 1 {{first}}\n+1 {{plus}}\n-9223372036854775808 {{min}}";
    for v in [
        "1",
        " 1 ",
        "+1",
        "01",
        "bad",
        "-9223372036854775808",
        "9223372036854775808",
    ] {
        message(exact, "en", Some(v), 20)
    }
    // Public compiled representations can be created without the compiler.
    for numeric_plural in [false, true] {
        let mut variants = vec![];
        for (key, text) in [
            (MatchKey::Wildcard, "wild"),
            (MatchKey::Wildcard, "last"),
            (MatchKey::Plural(PluralCategory::One), "first"),
            (MatchKey::Plural(PluralCategory::One), "duplicate"),
            (MatchKey::Exact("1".into()), "exact"),
            (MatchKey::Exact("1".into()), "later"),
        ] {
            let c = CompiledMessage::Match {
                selector: "n".into(),
                numeric_plural,
                variants: variants.clone(),
            };
            evaluate(&c, "en", Some("1"), usize::MAX);
            variants.push(CompiledVariant {
                key,
                pattern: text.into(),
            });
        }
    }
    let mut t = BTreeMap::from([
        (
            "en".into(),
            BTreeMap::from([
                ("greeting".into(), "Hello {name}".into()),
                ("close.ax".into(), "Close dialog".into()),
                ("dead.key".into(), "Unused".into()),
            ]),
        ),
        (
            "ar".into(),
            BTreeMap::from([
                ("greeting".into(), "مرحبا {wrong_arg}".into()),
                ("close.ax".into(), "Close dialog".into()),
            ]),
        ),
    ]);
    let r = BTreeSet::from(["greeting".into(), "close.ax".into(), "missing.key".into()]);
    let ax = BTreeSet::from(["close.ax".into()]);
    catalog("en", &t, &r, &ax);
    catalog("xx", &t, &r, &ax);
    for l in ["en", "ar"] {
        t.get_mut(l)
            .unwrap()
            .insert("close.ax".into(), " { ".into());
    }
    t.get_mut("ar").unwrap().insert("z".into(), "{".into());
    t.get_mut("en")
        .unwrap()
        .insert("greeting".into(), en.into());
    catalog("en", &t, &r, &ax);
    catalog("ar", &t, &r, &ax);
    // Equal ordinary text is allowed. An AX label can be translated,
    // missing from the base, or unchanged after Unicode trimming.
    let translated = BTreeMap::from([
        (
            "en".into(),
            BTreeMap::from([
                ("label".into(), "Close".into()),
                ("body".into(), "same".into()),
            ]),
        ),
        (
            "fr".into(),
            BTreeMap::from([
                ("label".into(), "Fermer".into()),
                ("body".into(), "same".into()),
                ("extra".into(), "".into()),
            ]),
        ),
        (
            "de".into(),
            BTreeMap::from([("label".into(), " Close\u{3000}".into())]),
        ),
    ]);
    catalog(
        "en",
        &translated,
        &["label".into(), "body".into(), "extra".into()].into(),
        &["label".into(), "extra".into()].into(),
    );
}
