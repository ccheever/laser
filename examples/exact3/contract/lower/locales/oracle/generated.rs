// Both native drivers consume the same grammar. The original writes framed
// answers to a pipe. The adapter compares every byte before advancing.
use super::*;
use contract_syntax::Node;
use std::collections::BTreeMap;
use std::io::{self, Read, Write};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn one<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.n(values.len())]
    }
    fn compose(&mut self, words: &[&str], max: usize, sep: &str) -> String {
        let mut s = String::new();
        for j in 0..self.n(max + 1) {
            if j > 0 {
                s.push_str(sep);
            }
            s.push_str(self.one(words));
        }
        s
    }
    fn tag(&mut self) -> String {
        let mut s = self
            .one(&[
                "ar", "ar", "he", "ar", "fa", "uz", "az", "und", "ku", "qaa", "ff", "en", "es",
                "fr", "zh", "de", "ckb", "nqo", "", "a", "abc", "AR",
            ])
            .to_string();
        for _ in 0..self.n(8) {
            s.push('-');
            s.push_str(self.one(&[
                "",
                "0",
                "u",
                "U",
                "t",
                "x",
                "a",
                "A",
                "9",
                "x",
                "b",
                "c9",
                "c@",
                "cA",
                "cB",
                "1A",
                "90",
                "@0",
                "A0",
                "B0",
                "A9",
                "h0",
                "ir",
                "AF",
                "US",
                "IL",
                "1a",
                "a1",
                "ca",
                "de",
                "ab",
                "123",
                "latn",
                "Arab",
                "Hebr",
                "Adlm",
                "Zzzz",
                "abcd",
                "1901",
                "abcde",
                "ABCDE",
                "a1234",
                "abcdefgh",
                "123456789",
                "nu",
                "arab",
                "Latn",
                "\0",
                "\n",
                "💬",
            ]));
        }
        s
    }
}

struct Stream {
    output: io::BufWriter<io::Stdout>,
    input: io::BufReader<io::Stdin>,
    expected: Vec<u8>,
    counts: BTreeMap<&'static str, usize>,
}
impl Stream {
    fn check(&mut self, key: &'static str, i: usize, detail: impl FnOnce() -> String, got: &[u8]) {
        *self.counts.entry(key).or_default() += 1;
        if cfg!(adapter) {
            let mut size = [0; 4];
            self.input.read_exact(&mut size).unwrap();
            self.expected.resize(u32::from_le_bytes(size) as usize, 0);
            self.input.read_exact(&mut self.expected).unwrap();
            if self.expected != got {
                eprintln!("first difference {key} input {i} {}", detail());
                eprintln!(
                    "Rust {:?}, K {:?}",
                    String::from_utf8_lossy(&self.expected),
                    String::from_utf8_lossy(got)
                );
                std::process::exit(1)
            }
        } else {
            self.output
                .write_all(&u32::try_from(got.len()).unwrap().to_le_bytes())
                .unwrap();
            self.output.write_all(got).unwrap();
        }
    }
}

fn node(tag: &str, a: Vec<Attr>, children: Vec<Node>) -> Node {
    Node::Element {
        tag: tag.to_owned(),
        attrs: a,
        positional: vec![],
        children,
        span: Span::default(),
        instance: 0,
    }
}

pub fn run(group: &str, count: usize, seed: u64) {
    let mut r = Rng(seed);
    let mut out = Stream {
        output: io::BufWriter::new(io::stdout()),
        input: io::BufReader::new(io::stdin()),
        expected: vec![],
        counts: BTreeMap::new(),
    };
    #[cfg(not(adapter))]
    let direction = icu_locale::LocaleDirectionality::new_extended();
    for i in 0..count {
        macro_rules! compare {
            ($key:literal,$value:expr,$input:expr) => {
                out.check(
                    $key,
                    i,
                    || format!("{:?}", $input),
                    format!("{:?}", $value).as_bytes(),
                )
            };
        }
        let tag = r.tag();
        let at = Span::point(u32::try_from(i).unwrap(), 1);
        if group == "locale" {
            #[cfg(adapter)]
            let rtl = cl_ffi::cl_strings_rtl(tag.as_bytes()).unwrap();
            #[cfg(not(adapter))]
            let rtl = tag
                .parse::<icu_locale::Locale>()
                .ok()
                .is_some_and(|l| direction.is_right_to_left(&l.id));
            compare!("cl_strings_rtl", rtl, tag);
            let name = format!("k{}-{}", r.next(), i);
            let base = if tag.is_empty() { "en" } else { &tag };
            let mut types = string_cases::shape(base, &[base, "fr"]);
            let table = std::sync::Arc::make_mut(types.shapes.strings.as_mut().unwrap());
            table
                .tables
                .get_mut(base)
                .unwrap()
                .insert(name.clone(), tag.clone());
            let mut l = string_cases::job(&Ty::String, &types);
            let mut asm = Asm::new();
            let args = (0..1 + r.n(6))
                .map(|j| {
                    if r.n(16) == 0 {
                        Expr::None(at)
                    } else if j == 0 {
                        Expr::Str(name.clone(), at)
                    } else {
                        Expr::NamedArg(
                            format!("v{j}"),
                            Box::new(if r.n(2) == 0 {
                                Expr::Number(1.0, at)
                            } else {
                                Expr::Str(tag.clone(), at)
                            }),
                            at,
                        )
                    }
                })
                .collect::<Vec<_>>();
            let call = l.text_call(&mut asm, &args, at, &Scope::default(), &mut 0);
            compare!(
                "cl_strings_text_call",
                (call, asm.finish(), &l.texts_used, l.locale),
                args
            );
            l.texts_used.insert(name.clone());
            if r.n(2) == 0 {
                l.texts_used.insert("é".into());
            }
            l.sets_locale = r.n(2) == 0;
            let baked = l.bake_texts();
            let plan = l.b.plan();
            let tables = plan
                .locales
                .iter()
                .map(|x| (plan.str(x.name), x.rtl, x.texts.start, x.texts.len))
                .collect::<Vec<_>>();
            compare!(
                "cl_declare_strings",
                (baked, tables, plan.locale, plan.format),
                (&name, &tag)
            );
            let texts = plan
                .texts
                .iter()
                .map(|t| (plan.str(t.key), plan.str(t.text)))
                .collect::<Vec<_>>();
            compare!("cl_strings_texts", texts, (&name, &tag));
            l.format = match r.n(16) {
                0 => None,
                1..=7 => Some(None),
                _ => Some(Some(exact_plan::SlotsId(0))),
            };
            let mut asm = Asm::new();
            let push = l.push_format_locale(&mut asm);
            compare!(
                "cl_strings_push_format_locale",
                (push, l.format, asm.finish()),
                tag
            );
            continue;
        }
        if group == "formats" {
            let other = r.tag();
            let tags = match r.n(12) {
                0 => vec![],
                1 => vec![&*tag, &*other, &*tag],
                2 => vec![&*other, "en"],
                _ => vec![&*tag],
            };
            let record = formats::record(&tag);
            out.check(
                "cl_formats_record",
                i,
                || format!("{tag:?}"),
                record.as_bytes(),
            );
            let mut answer = vec![];
            if let Some(records) = formats::records(tags.iter().copied()) {
                for row in records {
                    answer.extend(u32::try_from(row.len()).unwrap().to_le_bytes());
                    answer.extend(row.as_bytes());
                }
            }
            out.check("cl_formats_records", i, || format!("{tags:?}"), &answer);
            continue;
        }
        assert_eq!(group, "policy");
        let s = r.compose(
            &[
                "", "0", ".", "-", "+", "e", "1", "09", "99", "-3", "E", "e+", "e-", "308", "309",
                "\0", "\t", "１", "42",
            ],
            10,
            "",
        );
        compare!("cl_intersect_css_number", intersect::css_number(&s), s);
        let mut margin = String::new();
        for j in 0..r.n(7) {
            if j > 0 {
                margin.push_str(r.one(&[" ", "\x0c", "\n", "\t", "\r", "\x0b", "\u{a0}"]));
            }
            margin.push_str(r.one(&[
                &s,
                &s,
                "0",
                "-.5",
                "1E+3",
                "2e309",
                "4",
                "1.7976931348623157e308",
            ]));
            margin.push_str(r.one(&["px", "PX", "%", "Px", "", "em", "%"]));
        }
        let value = if r.n(16) == 0 {
            Expr::None(at)
        } else {
            Expr::Str(margin, at)
        };
        compare!(
            "cl_intersect_margin",
            intersect::margin(&value, Span::default()),
            value
        );
        let suffix = r.compose(
            &[
                "", "x", "/", "..", "é", "💡", "https:", "\n", "\r", "\u{301}", "\0", "\u{7f}",
                "\"", "\\", " ", "\t",
            ],
            6,
            "",
        );
        let page = format!(
            "{}{suffix}",
            r.one(&[
                "app:/",
                "https://",
                "http://",
                "//",
                "hTTps://",
                "about:blank",
                "/",
                ""
            ])
        );
        compare!("cl_frames_web_page", frames::web_page(&page), page);
        let mut items = vec![];
        for _ in 0..r.n(8) {
            items.push((
                r.one(&[
                    "src",
                    "partition",
                    "partition",
                    "sandbox",
                    "message",
                    "zoom",
                    "apple.inactiveSchedulingPolicy",
                    "id",
                ]),
                r.one(&[&page, &suffix, "?", "true", "throttle", "none", "suspend"]),
            ));
        }
        let frame = attrs(&items);
        let tag_name = r.one(&["iframe", "iframe", "div", &tag]);
        let pos = if r.n(2) == 0 {
            vec![]
        } else {
            vec![Expr::Str(page.clone(), at)]
        };
        compare!(
            "cl_frames_check",
            frames::check(tag_name, &pos, &frame),
            (tag_name, &pos, &frame)
        );
        let path = format!(
            "app:/{}/{}",
            r.one(&["tmp", "data", "cache", "tmp2", ""]),
            r.compose(&[".", "..", "file", &suffix, "a", ""], 5, "/")
        );
        let cmd = r.one(&[
            "navigate",
            "reload",
            "postMessage",
            "captureScreenshot",
            "traverseHistory",
            "stopLoading",
            "other",
            "openDevTools",
        ]);
        let mut args = vec![
            Expr::Str(suffix.clone(), at),
            Expr::Str(
                if cmd == "postMessage" {
                    suffix.clone()
                } else {
                    path
                },
                at,
            ),
        ];
        args.truncate(r.n(4));
        if !args.is_empty() && r.n(6) == 0 {
            args[0] = Expr::None(at);
        }
        let mut children = if r.n(16) == 0 {
            vec![Node::Children { span: at }]
        } else {
            vec![]
        };
        for _ in 0..r.n(5) {
            let mut a = vec![("id", r.one(&[&suffix, "?", &tag]))];
            if r.n(2) == 0 {
                a.push(("partition", "?"));
            }
            if r.n(3) == 0 {
                a.push(("id", &suffix));
            }
            children = vec![node(
                r.one(&["div", "iframe", "iframe"]),
                attrs(&a),
                children,
            )];
        }
        compare!(
            "cl_frames_is_frame_command",
            frames::is_frame_command(cmd, &args),
            (cmd, &args)
        );
        compare!(
            "cl_frames_check_command",
            frames::check_command(&children, cmd, &args),
            (&children, cmd, &args)
        );
        let mut items = vec![];
        for _ in 0..r.n(7) {
            items.push((
                r.one(&[
                    "datetime", "start", "format", "max", "end", "value", "start", "end", "id",
                ]),
                r.one(&[
                    "?",
                    "#NaN",
                    "#inf",
                    "#-inf",
                    "#0",
                    "#-0",
                    "#1",
                    "date-full",
                    "timer",
                    &tag,
                ]),
            ));
        }
        let t = r.one(&["progress", "time", "div", "progress"]);
        compare!(
            "cl_live_time_check",
            live_time::check(t, &attrs(&items), at),
            (t, &items)
        );
        let prop = r.one(&[
            "volume",
            "controlslist",
            "preload",
            "crossorigin",
            "seekforwardOffset",
            "playbackRate",
            "currentTime",
            "preferredPeakBitRate",
            "seekbackwardOffset",
            "preferredForwardBufferDuration",
            "playbackVisibilityThreshold",
            &tag,
        ]);
        let k = media::literal(prop);
        #[cfg(not(adapter))]
        let num = k.map(|k| match k {
            media::Literal::Words(w) => {
                if w.contains(&"auto") {
                    0
                } else {
                    1u64 << 32
                }
            }
            media::Literal::Controls => 1,
            media::Literal::Offset => 2,
            media::Literal::Fraction => 3,
            media::Literal::Rate => 4,
            media::Literal::Nonnegative => 5,
        });
        #[cfg(adapter)]
        let num = k.map(|x| x.0);
        compare!("cl_media_literal", num, prop);
        let kind = k.unwrap_or_else(|| media::literal("volume").unwrap());
        let sep = r.one(&[" ", "\u{2028}", "\t", "\u{a0}"]);
        let controls = r.compose(
            &[
                "",
                "nodownload",
                "noremoteplayback",
                "nofullscreen",
                "x",
                &suffix,
            ],
            6,
            sep,
        );
        let v = if r.n(2) == 0 {
            Expr::Number(f64::from_bits(r.next()), at)
        } else {
            attrs(&[(
                prop,
                r.one(&[
                    &controls,
                    &suffix,
                    "#-0",
                    "#0",
                    "#4",
                    "#NaN",
                    "#inf",
                    "true",
                    "?",
                    "auto",
                    "metadata",
                    "anonymous",
                ]),
            )])
            .remove(0)
            .value
        };
        compare!(
            "cl_media_check",
            media::check(kind, prop, &v, at),
            (prop, &v)
        );
        let mut items = vec![];
        for _ in 0..r.n(8) {
            items.push((
                r.one(&[
                    "poster",
                    "display",
                    "controls",
                    "controls",
                    "playsinline",
                    "metadata",
                    "seekbackwardOffset",
                    "seekto",
                    "stop",
                    "nexttrack",
                    "display",
                    "id",
                ]),
                r.one(&["true", "false", "?", "block", &tag]),
            ));
        }
        let a = attrs(&items);
        let player = r.one(&["div", "video", "audio", "audio", "audio", &tag]);
        compare!(
            "cl_media_check_session",
            media::check_session(player, &a),
            (player, &items)
        );
        compare!(
            "cl_media_audio_rows",
            media::audio_rows(player, &a, at),
            (player, &items)
        );
        let mut row = attrs(&[("metadata", "?")]).remove(0);
        let mut fields = vec![];
        for j in 0..r.n(8) {
            fields.push(if r.n(6) == 0 {
                Expr::None(at)
            } else {
                Expr::NamedArg(
                    r.one(&["title", "album", "artist", "artwork", &tag])
                        .to_owned(),
                    Box::new(Expr::Str(format!("{j}{suffix}"), at)),
                    at,
                )
            });
        }
        row.value = Expr::Call(
            r.one(&["MediaMetadata", "MediaMetadata", &tag]).to_string(),
            fields,
            at,
        );
        let ty = Ty::Record(r.one(&["MediaMetadata", "MediaMetadata", &tag]).to_string());
        let types = contract_types::Types::default();
        let mut l = string_cases::job(&ty, &types);
        let mut bindings = vec![];
        let result = l.media_metadata(&row, &Scope::default(), 0, &mut bindings);
        let ids = bindings
            .iter()
            .map(|b| (b.id, b.written))
            .collect::<Vec<_>>();
        compare!("cl_media_metadata", (result, ids, l.observed), (&ty, &row));
    }
    if cfg!(adapter) {
        assert_eq!(out.input.read(&mut [0]).unwrap(), 0);
        for (k, v) in out.counts {
            println!("{k} {v}");
        }
    }
}
