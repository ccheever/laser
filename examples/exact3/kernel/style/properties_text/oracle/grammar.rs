include!("properties_text_reference.inc");
mod c {
    include!("properties_bridge.inc");
}
use laser_style as k;
struct G(u64);
impl G {
    fn n(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn pick(&mut self, v: &[&'static str]) -> &'static str {
        v[self.n(v.len())]
    }
    fn num(&mut self) -> &'static str {
        self.pick(&[
            "",
            "1",
            "2",
            "3.7",
            "-1",
            "-3",
            "0",
            "-0",
            ".1",
            "1e6",
            "Infinity",
            "3.4028235e38",
            "1e309",
            "1e-400",
            "NaN",
            "1_0",
            "0.",
            "+2",
            "any",
            " ANY ",
            "6e-9",
            "-1e-40",
            "1e-300",
            "1e308",
            "\u{2001}2.5 ",
        ])
    }
    fn text(&mut self) -> String {
        let mut s = String::new();
        for _ in 0..self.n(9) {
            s += self.pick(&[
                "🍏",
                "|",
                "@",
                "|@|",
                "abc",
                " a ",
                "我",
                " ",
                "\n",
                "\r\n",
                "\t",
                "ab|cd",
                "  ",
                "\x0c",
                "\x00",
                "\u{200b}",
                "é",
                "\u{301}",
                " ",
                "🐈\n🐈",
                "\x0b",
                "👨‍👩‍👧‍👦",
                "|\n |",
                "\n\n\n",
                "verylongword",
            ])
        }
        s
    }
    fn gap(&mut self) -> &'static str {
        self.pick(&[
            "", " ", "\t", "\n", "/**/", "/*a/*b*/", "/*", " ", "\x0c", "\x0b", " ",
        ])
    }
    fn font(&mut self, i: usize) -> String {
        if i % 4001 == 0 {
            return (0..self.n(21))
                .map(|j| format!("\"a{j:03}\" 1"))
                .collect::<Vec<_>>()
                .join(", ");
        }
        if i % 97 == 0 {
            return self
                .pick(&[
                    "normal",
                    "NORMAL",
                    "/*a*/normal",
                    "normal 0",
                    "N\\6frmal",
                    "",
                    "\x00",
                    "'wght",
                    "'n\\75m\\31 '",
                    "'abc\\\r\nx'",
                ])
                .into();
        }
        let mut s = String::new();
        for j in 0..=self.n(3) {
            if j > 0 {
                s += self.pick(&[",", ", ", ",", "", ";", " "])
            }
            s += self.gap();
            s += self.pick(&[
                "'wght'",
                "'wght'",
                "\"wght\"",
                "'liga'",
                "'a b '",
                "'bad'",
                "\"abcde\"",
                "'éaa'",
                "'\\77 ght'",
                "'a\\\nxyz'",
                "'x\nxx'",
                "'a,bx'",
                "'a\"bc'",
                "tnum",
                "'font'",
                "'wght'",
                "'abcd",
                "'abcd\\",
                "'\\000041bcd'",
                "'\\110000xyz'",
            ]);
            s += self.gap();
            s += if i % 3 == 0 {
                self.num()
            } else {
                self.pick(&[
                    "",
                    "1",
                    "0",
                    "+2",
                    "On",
                    "OFF",
                    "-1",
                    "off/",
                    "65536",
                    "65535",
                    "65534",
                    "1.2",
                    "12e2",
                    "\\6f n",
                    "\\31",
                    "10928374820374",
                    "\\",
                    "/*",
                ])
            }
        }
        s
    }
}
fn equal(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn main() {
    let count = 1_000_000;
    let mut g = G(240157);
    let mut yes = [0usize; 14];
    let mut updates = G(240157);
    let mut stock = PropList::new();
    let mut live = c::Properties::new();
    for i in 0..count {
        let key = PropId::ALL[updates.n(PropId::ALL.len())];
        let v = match updates.n(6) {
            0 | 1 => None,
            2 => Some(PropValue::from(i as i64)),
            3 => Some(PropValue::from(i as f64)),
            4 => Some(PropValue::from(i % 3 != 0)),
            _ => Some(PropValue::from(updates.pick(&[
                "",
                "abc",
                "the property owns this text across replacements",
            ]))),
        };
        let old = match &v {
            Some(v) => stock.set(key, v.clone()),
            None => stock.remove(key),
        };
        assert_eq!(old, c::update(&mut live, key, v), "map {i} {key:?}");
        assert!(
            stock.iter().eq(live.iter().map(|(key, v)| (*key, v))),
            "order {i} {key:?}"
        );
        let a = g.pick(&[
            "none",
            "underline",
            "line-through",
            "start",
            "CENTER",
            "end",
            "pan-x",
            "x",
            "Y",
            "both",
            "",
            "pinch-zoom",
            "auto",
            "pan-left",
            "manipulation",
            "bad",
            "uNderline",
        ]);
        let b = g.pick(&[
            "",
            " ",
            "none",
            "line-through",
            "underline",
            "proximity",
            "mandatory",
            "start",
            "center",
            "end",
            "pan-y",
            "pinch-zoom",
            "pan-y pinch-zoom",
            "b",
            "\0",
        ]);
        let mut t = if i % 4 == 0 {
            a.to_owned()
        } else {
            format!("{a}{}{b}", g.gap())
        };
        if i % 67 == 0 {
            t = TouchAction::ALL[g.n(TouchAction::ALL.len())].name().into()
        }
        for mode in 0..4 {
            let id = lookup(mode, &t);
            assert_eq!(
                id,
                k::ks_pt_enum(mode, t.as_bytes()).unwrap(),
                "enum {i} {mode} {t:?}"
            );
            if id != u32::MAX {
                yes[mode as usize] += 1;
                if mode != 0 {
                    assert_eq!(
                        flags(mode, id),
                        k::ks_pt_flags(mode, id).unwrap(),
                        "flags {i} {mode} {t:?}"
                    )
                }
            }
        }
        let mut s = g.font(i);
        if i % 30011 == 0 {
            s = format!("'abcd' {}", "9".repeat(i % 32000))
        }
        for axes in [false, true] {
            let (code, words, text, lookup) = font(&s, axes);
            let mut dst = [0; 32];
            let got = k::ks_pt_font(s.as_bytes(), axes, &mut dst).unwrap();
            assert_eq!(code, got, "font {i} {axes} {s:?}");
            if code <= 16 {
                yes[4 + axes as usize] += 1;
                let pairs = &dst[..code as usize * 2];
                assert_eq!(words, pairs, "pairs {i} {s:?}");
                let mut buf = [0; 1024];
                let n = k::ks_pt_font_text(pairs, axes, &mut buf).unwrap();
                assert_eq!(text.as_bytes(), &buf[..n as usize], "css {i} {s:?}");
                assert_eq!(
                    lookup,
                    k::ks_pt_lookup(pairs, u32::from_be_bytes(*b"wght")).unwrap(),
                    "get {i} {s:?}"
                );
            }
        }
        let words = [g.num(), g.num(), g.num(), g.num()];
        let mut p = props(words);
        let r = Range::of(&p);
        let kr = c::range(&p);
        assert!(
            equal(r.min, kr.min)
                && equal(r.max, kr.max)
                && r.step.map(f64::to_bits) == kr.step.map(f64::to_bits),
            "range {i} {words:?} {r:?} {kr:?}"
        );
        let x = r.shown(&p);
        let y = c::sanitize(&kr, 0., Some(words[3].as_bytes()));
        assert!(equal(x, y), "shown {i} {words:?} {x} {y}");
        let progress = Progress::of(&p);
        let kp = c::progress(&p);
        assert!(
            equal(progress.value, kp.value)
                && equal(progress.max, kp.max)
                && equal(
                    progress.fraction(),
                    k::ks_pt_fraction(kp.value, kp.max).unwrap()
                ),
            "progress {i} {words:?}"
        );
        yes[6] += r.step.is_some() as usize;
        yes[7] += (x > 0.) as usize;
        yes[8] += (progress.value > 0.) as usize;
        let kind = g.pick(&[
            "text", "radio", "password", "date", "email", "range", "url", "progress", "url ",
            "tel", "search", "text", "switch", "",
        ]);
        let tag = g.pick(&["", "textarea", "option", "Textarea", "wat"]);
        let role = g.pick(&["switch", "heading", "wrong", ""]);
        p.set(PropId::Type, kind.into());
        p.set(PropId::SemanticTag, tag.into());
        p.set(PropId::AccessibilityRole, role.into());
        p.set(PropId::Maxlength, (g.n(35) as i64 - 2).into());
        let before = g.text();
        let after = g.text();
        assert_eq!(
            ctl::text_maxlength(&p),
            c::maxlength(&p),
            "limit {i} {kind:?} {tag:?}"
        );
        assert_eq!(
            ctl::limit_text(&p, &before),
            c::limit(&p, &before),
            "limit {i} {before:?}"
        );
        assert_eq!(
            ctl::option_label(&before),
            c::label(&before),
            "label {i} {before:?}"
        );
        yes[9] += ctl::text_maxlength(&p).is_some() as usize;
        yes[10] += (!ctl::option_label(&before).is_empty()) as usize;
        let node = if g.n(4) == 0 {
            NodeType::Text
        } else {
            NodeType::Control
        };
        let has_value = i & 1 != 0;
        let has_start = i & 2 != 0;
        if !has_value {
            p.remove(PropId::Value);
        }
        if has_start {
            p.set(PropId::Start, true.into());
        }
        let control = ctl::control_kind(node, &p);
        assert_eq!(
            control.map_or(u32::MAX, |x| x as u32),
            k::ks_control_control_kind(node as u32, kind.as_bytes(), role.as_bytes(), has_value, has_start).unwrap(),
            "control {i} {kind:?} {role:?}"
        );
        assert_eq!(ctl::is_option_node(node, &p),
            k::ks_control_is_option_node(node as u32, tag.as_bytes()).unwrap(), "option {i} {tag:?}");
        let mut a = vec![0; before.len()];
        let mut b = vec![0; after.len()];
        let choice = ctl::Choice {
            view: i as u32, value: before.clone(), label: after.clone(), disabled: has_value,
        }.clone();
        let copied = k::ks_control_choice_copy(i as u32, has_value, before.as_bytes(), after.as_bytes(), &mut a, &mut b).unwrap();
        assert_eq!((copied.view, copied.disabled, copied.value, copied.label),
            (choice.view, choice.disabled as u32, 0, 1), "choice {i}");
        assert_eq!(a, choice.value.as_bytes(), "value {i}");
        assert_eq!(b, choice.label.as_bytes(), "label {i}");
        yes[13] += control.is_some() as usize;
        let edit = d::Edit::between(&before, &after);
        assert_eq!(
            edit,
            c::between(&before, &after),
            "edit {i} {before:?} {after:?}"
        );
        let mut dec = d::Decorations {
            value: before.clone(),
            spans: vec![],
        };
        for _ in 0..g.n(5) {
            dec.spans.push(d::Span {
                name: "xx".into(),
                range: d::Range {
                    start: g.n(9) as u32,
                    end: g.n(27) as u32,
                },
            })
        }
        assert_eq!(
            dec.resolve(&after),
            c::resolve(&dec, &after),
            "resolve {i} {dec:?} {after:?}"
        );
        yes[11] += (before != after) as usize;
        let meta = g.n(8400);
        let (m, par, w, runs) = layout(&before, meta);
        let a = m.measure(&runs, &par, w);
        let b = c::measure(&m, &runs, &par, w);
        assert_eq!(
            floats(a),
            floats(b),
            "measure {i} {meta} {before:?} {a:?} {b:?}"
        );
        yes[12] += a.first_baseline.is_some() as usize;
        if i < 256 {
            let mut raw = before.into_bytes();
            raw.push(i as u8);
            if std::str::from_utf8(&raw).is_err() {
                assert!(!k::ks_pt_edit(&raw, &[], &mut [0; 6]).unwrap());
                for axes in [false, true] {
                    assert_eq!(k::ks_pt_font(&raw, axes, &mut [0; 32]).unwrap(), 23)
                }
                for mode in 0..4 {
                    assert_eq!(k::ks_pt_enum(mode, &raw).unwrap(), u32::MAX)
                }
            }
        }
    }
    println!("{count} {yes:?}");
    println!("{:?}", ctl::ks_pt_math());
}
