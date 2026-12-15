use super::*;
#[cfg(not(adapter))]
use media::Literal::*;
pub fn run() {
    let a = media::AUDIO;
    let mut tag = vec![
        a.node_type as u8,
        a.fixed_props[0].0 as u8,
        a.positional.unwrap() as u8,
    ];
    tag.extend(a.fixed_props[0].1.as_bytes());
    println!(
        "audio\tcl_locales_is(s: CL_MEDIA_AUDIO, word: {})",
        lit(tag)
    );
    for name in [
        "preload",
        "crossorigin",
        "controlslist",
        "volume",
        "playbackVisibilityThreshold",
        "playbackRate",
        "currentTime",
        "preferredPeakBitRate",
        "preferredForwardBufferDuration",
        "seekbackwardOffset",
        "seekforwardOffset",
        "Volume",
    ] {
        let Some(k) = media::literal(name) else {
            println!("literal\tcl_media_literal({})==CL_LOCALES_BAD", lit(name));
            continue;
        };
        #[cfg(adapter)]
        let kind = k.0;
        #[cfg(not(adapter))]
        let kind: u64 = match k {
            Words(w) => {
                if w.contains(&"auto") {
                    0
                } else {
                    1 << 32
                }
            }
            Controls => 1,
            Offset => 2,
            Fraction => 3,
            Rate => 4,
            Nonnegative => 5,
        };
        let mut vals = vec!["?", "x", ""];
        #[cfg(not(adapter))]
        if let Words(w) = k {
            vals.extend(w);
        }
        #[cfg(adapter)]
        if kind as u32 == 0 {
            vals.extend(if kind == 0 {
                media::PRELOAD.as_slice()
            } else {
                media::CROSS.as_slice()
            });
        }
        match kind as u32 {
            0 => vals.push("#1"),
            1 => vals.extend([
                "nodownload",
                "noremoteplayback",
                "nofullscreen",
                " nodownload\u{2028}nofullscreen\t noremoteplayback ",
                "x nodownload",
                "nodownload x",
                "\u{a0}",
            ]),
            _ => vals.extend([
                "#-1",
                "#-0",
                "#0",
                "#0.001",
                "#0.25",
                "#1",
                "#1.01",
                "#4",
                "#4.1",
                "#inf",
                "#-inf",
                "#NaN",
                "#1.7976931348623157e308",
            ]),
        }
        for v in vals {
            let a = attrs(&[(name, v)]);
            let r = media::check(k, name, &a[0].value, a[0].span);
            println!(
                "literal\tcl_locales_test_literal(name: {}, kind: {kind}, data: {}, {})",
                lit(name),
                lit(projection::pack(&a)),
                diag(r)
            );
        }
    }
    let source = include_str!("attr_cuts.rs");
    let video = source
        .split_once("video \\\"/clip.mp4\\\" ")
        .unwrap()
        .1
        .split_once('=')
        .unwrap()
        .0;
    for tag in ["video", "audio", "div"] {
        for action in media::SESSION_ACTIONS.iter().copied().chain([
            "seekforwardOffset",
            "seekbackwardOffset",
            video,
        ]) {
            for items in [
                vec![(action, "?")],
                vec![(action, "?"), ("metadata", "?")],
                vec![("id", "a"), (action, "?"), ("stop", "?")],
            ] {
                let a = attrs(&items);
                println!(
                    "session\tcl_locales_test_session(tag: {}, data: {}, {})",
                    lit(tag),
                    lit(projection::pack(&a)),
                    diag(media::check_session(tag, &a))
                );
            }
        }
    }
    let d = ("display", "inline");
    for tag in ["div", "audio"] {
        for items in [
            vec![],
            vec![d],
            vec![("controls", "true"), d],
            vec![("controls", "false"), d],
            vec![("controls", "?")],
            vec![d, ("controls", "?"), ("display", "grid")],
            vec![d, ("controls", "false"), ("controls", "true")],
            vec![("controls", "true"), ("controls", "?"), d],
            vec![d, ("poster", "?")],
            vec![("playsinline", "true")],
            vec![("playbackVisibilityThreshold", "?")],
        ] {
            let a = attrs(&items);
            let mut rows = vec![];
            let r = media::audio_rows(tag, &a, Span::default()).map(|result| {
                for x in result.unwrap_or_default() {
                    if x.written {
                        rows.push(x.span.line);
                        continue;
                    }
                    match x.value {
                        Expr::Number(n, _) => rows.push(n as u32),
                        Expr::Str(s, _) => {
                            assert_eq!(s, "none");
                            rows.push(0xfffffffc)
                        }
                        Expr::Ternary(test, yes, no, _) => {
                            assert!(matches!(*no,Expr::Str(ref s,_) if s=="none"));
                            rows.extend([0xfffffffb, test.span().line, yes.span().line]);
                        }
                        _ => unreachable!(),
                    }
                }
            });
            println!(
                "audio\tcl_locales_test_audio(tag: {}, data: {}, words: {}, {})",
                lit(tag),
                lit(projection::pack(&a)),
                lit(rows
                    .into_iter()
                    .flat_map(u32::to_le_bytes)
                    .collect::<Vec<_>>()),
                diag(r)
            );
        }
    }
    for ty in [
        Ty::String,
        Ty::Record("Other".into()),
        Ty::Record("MediaMetadata".into()),
    ] {
        let record = if let Ty::Record(n) = &ty {
            n.as_str()
        } else {
            ""
        };
        for call in ["MediaMetadata", "other"] {
            for names in [
                vec![],
                vec!["title", "album", "artist", "artwork"],
                vec!["", "title"],
                vec!["album", "album", "other"],
            ] {
                let mut args = vec![];
                let mut data = vec![];
                for (i, name) in names.iter().enumerate() {
                    let at = Span::point(i as u32 + 1, 2);
                    args.push(if name.is_empty() {
                        Expr::None(at)
                    } else {
                        Expr::NamedArg(name.to_string(), Box::new(Expr::None(at)), at)
                    });
                    projection::row(&mut data, name, if name.is_empty() { 0 } else { 4 }, &[]);
                }
                let mut a = attrs(&[("metadata", "?")]).remove(0);
                a.value = Expr::Call(call.into(), args, a.span);
                let types = contract_types::Types::default();
                let mut l = string_cases::job(&ty, &types);
                let mut bindings = vec![];
                let r = l.media_metadata(&a, &Scope::default(), 0, &mut bindings);
                let mut words = vec![];
                for (x, e) in bindings.iter().zip(l.observed) {
                    words.push(x.id as u32);
                    words.push(match e {
                        Expr::Member(_, field, _) => {
                            assert_eq!(
                                field,
                                ["title", "artist", "album", "artwork"][words.len() / 2]
                            );
                            0
                        }
                        _ => e.span().line,
                    });
                }
                println!(
                    "metadata\tcl_locales_test_metadata(record_type: {}, ty: {}, call: {}, args: {}, words: {}, {})",
                    lit(record),
                    lit(ty.to_string()),
                    lit(call),
                    lit(data),
                    lit(words
                        .into_iter()
                        .flat_map(u32::to_le_bytes)
                        .collect::<Vec<_>>()),
                    diag(r)
                );
            }
        }
    }
}
