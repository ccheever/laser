use super::{
    arg_input::{Args, IDS},
    record,
};
use crate::{checks::check_command, Scope, Shapes, Ty};
use contract_syntax::{Expr, Span, UnOp, HOST_COMMANDS};
fn site(i: u32) -> Span {
    Span::at(i + 2, 2, i + 2, i + 3)
}
fn num(n: f64, i: u32) -> Expr {
    Expr::Number(n, site(i))
}
fn word(s: &str, i: u32) -> Expr {
    Expr::Str(s.into(), site(i))
}
fn flag(i: u32) -> Expr {
    Expr::Bool(true, site(i))
}
fn named(s: &str, x: Expr, i: u32) -> Expr {
    Expr::NamedArg(s.into(), Box::new(x), site(i))
}
fn neg(e: Expr, i: u32) -> Expr {
    Expr::Unary(UnOp::Neg, Box::new(e), site(i))
}
fn list(items: Vec<Expr>, i: u32) -> Expr {
    Expr::List(items, site(i))
}
fn cmd(name: &str, args: Vec<Expr>, s: &Shapes) {
    let mut scope = Scope::default();
    scope.push(vec![
        (
            "hits".into(),
            crate::Ref::Item(0),
            Ty::List(Box::new(Ty::Record("Hit".into()))),
        ),
        (
            "short".into(),
            crate::Ref::Item(1),
            Ty::BoundedList(Box::new(Ty::Record("Hit".into())), 6),
        ),
        ("sound".into(), crate::Ref::Item(2), Ty::String),
        ("on".into(), crate::Ref::Item(3), Ty::Bool),
        ("sample".into(), crate::Ref::Item(4), Ty::Number),
        (
            "attrs".into(),
            crate::Ref::Item(5),
            Ty::Record("Hit".into()),
        ),
    ]);
    let mut q = Args::new(name, &args, s);
    let outcome = check_command(name, &args, &scope, s, "Main", site(0));
    let (code, msg) = match outcome {
        Ok(()) => (0, String::new()),
        Err(e) => {
            let id = IDS
                .iter()
                .position(|id| *id == e.id)
                .unwrap_or_else(|| panic!("{name} {args:?}: {e:?}"));
            let pos = if e.span == site(0) {
                0
            } else {
                1 + q.items.iter().position(|x| x.span() == e.span).unwrap()
            };
            ((pos as u32) << 8 | id as u32, e.message)
        }
    };
    for i in 0..q.items.len() {
        if let Ok(t) = crate::infer(q.items[i], &scope, s) {
            q.reply(i, &t, s)
        }
    }
    record(
        "command",
        &q.p,
        name,
        &q.names,
        "Main",
        &q.owner,
        code,
        msg.as_bytes(),
    )
}
pub fn run() {
    let mut s = Shapes::default();
    let standard = |name: &str, args| cmd(name, args, &s);
    for name in [
        "custom",
        "showNotification",
        "closeNotification",
        "setAppBadge",
        "clearAppBadge",
        "copyText",
        "relaunch",
        "preventDefault",
        "exitFullscreen",
        "setWindowOpacity",
        "hideWindow",
        "close",
        "stopPropagation",
        "scrollBy",
        "removeAllRanges",
        "setPageZoom",
        "setMode",
        "postMessage",
        "setRootFontSize",
        "openURL",
        "requestPermission",
        "showOpenFilePicker",
        "showSaveFilePicker",
        "showDirectoryPicker",
        "saveFile",
        "share",
        "scrollIntoView",
        "observe",
        "observeError",
        "observeAttributes",
        "requestMIDIAccess",
        "sendMIDI",
        "blur",
        "focus",
    ] {
        for count in 0..=4 {
            standard(name, (1..=count).map(|i| word("s", i)).collect());
            standard(name, (1..=count).map(|i| num(1., i)).collect());
        }
    }
    for name in ["setWindowOpacity", "setPageZoom", "setRootFontSize"] {
        for x in [-2., -0., 0., 0.01, 1., 1.000001] {
            standard(name, vec![num(x, 1)]);
            standard(name, vec![neg(num(x, 2), 1)]);
        }
        for v in [
            "0%", "100%", "1e-8%", "01%", "1.%", "+4.3%", "-1%", " .4%", "100", "1e999%", "medium",
            "",
        ] {
            standard(name, vec![word(v, 1)])
        }
        standard(name, vec![flag(1)]);
    }
    for n in [
        "openURL",
        "requestPermission",
        "showOpenFilePicker",
        "showSaveFilePicker",
        "showDirectoryPicker",
        "saveFile",
    ] {
        for i in 0..3 {
            let mut a = vec![word("id", 1), word("path", 2), word("read", 3)];
            a[i] = named("s", word("text", 5), 4);
            standard(n, a);
        }
    }
    for n in ["read", "readwrite", "write", ""] {
        standard(
            "requestPermission",
            vec![word("x", 1), word("a", 2), word(n, 3)],
        )
    }
    standard("showOpenFilePicker", vec![word("id", 1), flag(2)]);
    standard(
        "showOpenFilePicker",
        vec![word("id", 1), named("x", flag(3), 2)],
    );
    standard("scrollBy", vec![word("x", 1), num(0., 2), num(4., 3)]);
    standard("scrollBy", vec![word("x", 1), num(0., 2), flag(3)]);
    standard("postMessage", vec![word("x", 1), flag(2)]);
    standard("setMode", vec![word("x", 1), flag(2)]);
    for x in [word("body", 3), flag(3)] {
        standard(
            "saveFile",
            vec![
                word("id", 1),
                named("text", x, 2),
                named("suggestedName", word("x", 5), 4),
            ],
        )
    }
    for key in ["title", "url", "text", "files", "bad"] {
        for arg in [
            word("body", 2),
            flag(2),
            list(vec![], 2),
            list(vec![word("bad", 3)], 2),
            list(vec![word("app:/f", 3), word("#id", 4)], 2),
            list(vec![word("#", 3)], 2),
        ] {
            standard("share", vec![named(key, arg, 1)])
        }
    }
    standard(
        "share",
        vec![
            named("text", word("s", 2), 1),
            named("text", word("x", 4), 3),
        ],
    );
    for key in ["row", "offset", "block", "inline", "behavior", "other"] {
        for v in [
            "bad", "center", "start", "end", "nearest", "auto", "instant", "smooth",
        ] {
            standard(
                "scrollIntoView",
                vec![word("x", 1), named(key, word(v, 3), 2)],
            );
        }
        for x in [word("bad", 4), num(3., 4)] {
            standard(
                "scrollIntoView",
                vec![word("x", 1), num(1., 2), named(key, x, 3)],
            )
        }
    }
    standard(
        "scrollIntoView",
        vec![
            word("a", 1),
            named("block", word("start", 3), 2),
            named("block", word("start", 5), 4),
        ],
    );
    for k in 0..=255 {
        let a = |v: Vec<u8>| {
            list(
                v.iter()
                    .enumerate()
                    .map(|(i, b)| num(*b as f64, i as u32 + 10))
                    .collect(),
                2,
            )
        };
        for bytes in [vec![k], vec![k, 0, 1], vec![144, 1, k], vec![240, k]] {
            standard("sendMIDI", vec![word("x", 1), a(bytes)])
        }
    }
    for x in [
        num(-1., 3),
        num(256., 3),
        num(1.5, 3),
        neg(neg(num(250., 5), 4), 3),
        neg(num(128., 4), 3),
    ] {
        standard("sendMIDI", vec![word("x", 1), list(vec![x], 2)])
    }
    let data = || list(vec![num(255., 3)], 2);
    standard("sendMIDI", vec![word("x", 1), list(vec![], 2)]);
    standard("sendMIDI", vec![word("x", 1), data(), num(1., 4)]);
    for key in ["at", "bad"] {
        for v in [num(1., 5), word("x", 5)] {
            standard("sendMIDI", vec![word("x", 1), data(), named(key, v, 4)])
        }
    }
    standard(
        "sendMIDI",
        vec![
            word("x", 1),
            data(),
            named("at", num(1., 5), 4),
            named("at", num(1., 7), 6),
        ],
    );
    standard("sendMIDI", vec![word("x", 1), named("at", num(1., 5), 4)]);
    for (a, b) in [
        ("text", "suggestedName"),
        ("suggestedName", "text"),
        ("bogus", "suggestedName"),
        ("text", "bogus"),
    ] {
        standard(
            "saveFile",
            vec![
                word("x", 1),
                named(a, word("", 4), 2),
                named(b, word("", 5), 3),
            ],
        );
    }
    audio();
    s.actions.insert("other".into(), "Elsewhere".into());
    s.actions.insert("local".into(), "Main".into());
    for n in ["other", "local"] {
        cmd(n, vec![], &s)
    }
}

fn audio() {
    let mut s = Shapes::default();
    let id = |name: &str, i| Expr::Ident(name.into(), site(i));
    for n in [
        "haptic",
        "playSound",
        "playSounds",
        "stopSounds",
        "setSounds",
    ] {
        for args in [
            vec![],
            vec![flag(1)],
            vec![word("x", 1)],
            vec![word("x", 1), word("s", 2)],
            vec![id("sound", 1)],
        ] {
            cmd(n, args, &s)
        }
    }
    for text in exact_plan::HAPTIC_KINDS.into_iter().chain([
        "",
        "impax",
        "heavy",
        "MEDIUM",
        "  Light\t",
        "impact-Heavy",
        "\u{2003}heavy ",
        "Notification-warning",
        "notification-success",
        "notification-impact-soft",
        "notify",
        "selectio",
        "seletion",
        "β",
        "Impact",
        "selection!",
        "soft ",
        "💧",
    ]) {
        cmd("haptic", vec![word(text, 1)], &s)
    }
    for (x, y) in [("error", "foo"), ("foo", "bar"), ("warning", "selection")] {
        cmd(
            "haptic",
            vec![Expr::Ternary(
                Box::new(flag(2)),
                Box::new(word(x, 3)),
                Box::new(word(y, 4)),
                site(1),
            )],
            &s,
        );
        cmd(
            "haptic",
            vec![Expr::Match {
                subject: Box::new(Expr::Some(Box::new(flag(6)), site(5))),
                var: "v".into(),
                some: Box::new(word(x, 3)),
                none: Box::new(word(y, 4)),
                span: site(1),
            }],
            &s,
        );
        cmd(
            "haptic",
            vec![Expr::Let {
                name: "k".into(),
                value: Box::new(word(x, 3)),
                body: Box::new(word(y, 4)),
                span: site(1),
            }],
            &s,
        );
    }
    for key in ["zip", "cat", "cut", "cot", "bat", "a", "猫"] {
        s.sounds.insert(key.to_string());
        for n in ["ct", "cot", "abc", "a", "b", "猫a", "cat", ""] {
            cmd("playSound", vec![word(n, 1)], &s)
        }
    }
    cmd("playSound", vec![word("cat", 1), num(1., 2)], &s);
    for name in ["playSound", "stopSounds", "setSounds"] {
        let base = || {
            if name == "playSound" {
                vec![word("cat", 1)]
            } else {
                vec![]
            }
        };
        for k in [
            "gain",
            "group",
            "at",
            "playbackRate",
            "pan",
            "ramp",
            "speed",
        ] {
            let mut a = base();
            let val = |i| {
                if k == "group" {
                    word("", i)
                } else {
                    num(1., i)
                }
            };
            a.extend([named(k, val(3), 2), named(k, val(5), 4)]);
            cmd(name, a, &s);
            for value in [
                flag(3),
                word("voice", 3),
                id("sample", 3),
                neg(num(1., 4), 3),
                neg(neg(num(1., 5), 4), 3),
            ]
            .into_iter()
            .chain(
                [
                    -3., -1.01, -1., -0., 0., 0.1, 0.25, 0.99, 1., 1.1, 4., 4.1, 1000.,
                ]
                .map(|n| num(n, 3)),
            ) {
                let mut a = base();
                a.push(named(k, value, 2));
                cmd(name, a, &s);
            }
        }
    }
    cmd("playSounds", vec![named("hits", flag(2), 1)], &s);
    cmd("playSounds", vec![list(vec![], 1)], &s);
    cmd("playSounds", vec![list(vec![flag(2)], 1)], &s);
    cmd("playSounds", vec![id("hits", 1)], &s);
    for n in 0..=7 {
        let fields = [
            ("src", Ty::String),
            ("at", Ty::Number),
            ("gain", Ty::Number),
            ("group", Ty::String),
            ("playbackRate", Ty::Number),
            ("pan", Ty::Number),
            ("x", Ty::Bool),
        ];
        for wrong in 0..=n * 2 {
            s.map.insert(
                "Hit".into(),
                fields[..n]
                    .iter()
                    .enumerate()
                    .map(|(i, (k, v))| {
                        (
                            (if wrong == 2 * i { "bad" } else { *k }).into(),
                            if wrong == 2 * i + 1 {
                                Ty::Bool
                            } else {
                                v.clone()
                            },
                        )
                    })
                    .collect(),
            );
            for key in ["hits", "short"] {
                cmd("playSounds", vec![id(key, 1)], &s)
            }
        }
    }
    cmd("observeAttributes", vec![id("attrs", 1)], &s);
    s.map
        .insert("Hit".into(), vec![("kind".into(), Ty::String)]);
    s.declared.insert("Hit".into());
    let ctor = || Expr::Call("Hit".into(), vec![named("kind", word("v", 6), 5)], site(2));
    cmd("observeAttributes", vec![ctor()], &s);
    cmd(
        "observe",
        vec![word("test", 1), ctor(), word("warn", 3)],
        &s,
    );
    cmd("observe", vec![word("test", 1), ctor(), flag(3)], &s);
    for t in [
        Ty::String,
        Ty::Number,
        Ty::Bool,
        Ty::Unit,
        Ty::Record("Hit".into()),
    ] {
        s.fns.insert("mk".into(), (vec![], t.clone()));
        s.fns.insert("wrap".into(), (vec![Ty::Number], t));
        cmd(
            "observeAttributes",
            vec![Expr::Call("mk".into(), vec![], site(2))],
            &s,
        );
        cmd(
            "observeAttributes",
            vec![Expr::Call("wrap".into(), vec![num(1., 3)], site(2))],
            &s,
        );
    }
    cmd(
        "sendMIDI",
        vec![word("out", 1), list(vec![num(0., 3), id("sample", 4)], 2)],
        &s,
    );
}
