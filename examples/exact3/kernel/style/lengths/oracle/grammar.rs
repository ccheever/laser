include!("lengths_reference.inc");
mod c {
    include!("lengths_bridge.inc");
    pub fn read(s: &[u8], mask: &[u64], header: bool, prev: u32) -> (u32, [u32; 6]) {
        let mut data = [0; 6];
        let status = k::ks_len_read(s, mask, header, prev, &mut data).unwrap();
        (status, data)
    }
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
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
        v[self.n(v.len())]
    }
    fn gap(&mut self) -> &'static str {
        self.pick(&[
            "", " ", " ", "", "\t", "\r\n", "\x0c", "\x0b", " ", "\u{2000}",
        ])
    }
    fn number(&mut self) -> &'static str {
        self.pick(&[
            "",
            "-0",
            "0",
            "0.1",
            "1",
            "1.",
            "+2",
            "1e4",
            "1e-45",
            "1e309",
            "-1.4",
            ".5",
            "-9",
            "3.4028235e38",
            "NaN",
            "inf",
            "1_1",
            "１",
            "e+",
            "25.5",
            "1e-99",
            "1.7e5",
        ])
    }
    fn text(&mut self) -> String {
        let mut s = String::new();
        for _ in 0..self.n(8) {
            s += self.pick(&[
                "",
                "'it'",
                "space.lg",
                "serif",
                "-apple-system",
                "SYSTEM-UI",
                "a",
                "1px",
                "italic",
                "400",
                "700",
                "\0",
                ",",
                "/",
                " 🍏",
                "\u{200b}",
                "\"a,b\"",
                "+2",
                "\x0c",
                "-exact-body",
                "#123",
                "/2em",
                "monospace",
            ]);
            s += self.gap();
        }
        s
    }
    fn value(&mut self) -> String {
        let name = TEXT_STYLES[self.n(TEXT_STYLES.len())];
        let mut s = match self.n(13) {
            0 => format!("-exact-{}", name.name),
            1 => name.alias.to_string(),
            2 => format!("-EXACT-{}", LENGTH_RAMPS[self.n(LENGTH_RAMPS.len())].0),
            3 => self
                .pick(&[
                    "-exact-title-1",
                    "-exact-caption-2",
                    "-exact-hairline",
                    "-exact-Title-3",
                    "-exact-T-itle",
                    "-exact-body",
                    "-exact-bod-y",
                ])
                .into(),
            4 | 5 => format!(
                "{}(-exact-{}{},{}{}{})",
                self.pick(&["Min", "min", "min ", "max"]),
                name.name,
                self.gap(),
                self.gap(),
                self.number(),
                self.pick(&["", "px", "PX", "rem"])
            ),
            6 => self.text(),
            _ => format!(
                "{}{}",
                self.number(),
                self.pick(&[
                    "em", "Rem", "EM", "px", "px", "vmin", "VH", "svw", "dvh", "vMAX", "vw", "lvh",
                    "e", "rEm", ""
                ])
            ),
        };
        if self.n(3) == 0 {
            s = format!("{}{}{}", self.gap(), s, self.gap())
        }
        s
    }
    fn expr(&mut self) -> String {
        let mut s = self
            .pick(&[
                "calc(", "calc(", "CLAMP(", "max(", "min(", "0 ", "", "red(", "(", "", "\0",
            ])
            .to_string();
        for _ in 0..self.n(8) {
            s += self.pick(&[
                "scale",
                "space.md",
                "space.lg",
                "space.xl",
                "radius.sm",
                "space.xs",
                "0",
                "4px",
                "4.0",
                "y",
                "x_y",
                "inset",
                "(",
                "rgb(",
                "#",
                "-1",
                "a.space.lg",
                "radius.full",
                "é",
                "min(",
                "calc(",
                "1e-2px",
                ";",
                ")",
                "",
                "space.md-3",
            ]);
            s += self.pick(&[
                " ", "", ",", " × ", " + ", ")", " * 2 ", " / ", "\r\n", "\u{2000}", "\x0b", "(",
            ]);
        }
        if self.n(2) == 0 {
            s.push(')')
        }
        if self.n(8) == 0 {
            s = scale::SCALE[self.n(scale::SCALE.len())].name.into()
        }
        s
    }
}
fn candidate(bytes: &[u8], id: StyleId) -> ([u32; 4], Vec<u8>) {
    let mask = StyleMask::of(id);
    let mut pos = 0;
    let mut result = vec![0, 0];
    let mut state = [u32::MAX; 3];
    for header in [true, false] {
        let (status, d) = c::read(&bytes[pos..], &mask.words, header, u32::MAX);
        let mut row = [0; 6];
        let event =
            k::ks_len_advance(&bytes[pos..], &mask.words, false, &mut state, &mut row).unwrap();
        assert_eq!((event, row), (status, d), "cursor {bytes:?} {id:?} {pos}");
        pos += d[0] as usize;
        match status {
            0 => return ([0, pos as u32, 0, 0], result),
            4 => return ([4, pos as u32, d[5], (bytes.len() - pos) as u32], result),
            1 if d[1] == 0 => break,
            1 => continue,
            2 => {
                result[0] = 1;
                result.extend(c::prefix(d[1], d[2], d[3], f32::from_bits(d[4])));
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(
        k::ks_len_advance(&bytes[pos..], &mask.words, false, &mut state, &mut [0; 6]).unwrap(),
        6,
        "end {bytes:?} {id:?}"
    );
    ([1, pos as u32, 0, 0], result)
}
fn main() {
    let n = 1000000;
    let mut g = G(789153);
    let mut counts = [0usize; 21];
    // MetricValue holds a static str. Keep one deterministic arena
    // for the life of this example process.
    let mut numbers = G(789153);
    let arena: &'static [String] = Vec::leak(
        (0..8192)
            .map(|i| {
                format!(
                    "{}{}{}{}%",
                    numbers.gap(),
                    numbers.number(),
                    numbers.pick(&["", "+", "e", "E-", ".", " ", "%"]),
                    i
                )
            })
            .collect::<Vec<_>>(),
    );
    for i in 0..n {
        let id = StyleId::from_bit(g.n(256) as u32).unwrap();
        let s = g.value();
        for (j, a) in [
            r::parse(&s),
            r::named_length(&s).map(|u| (u, 1.)),
            r::text_style(&s).map(|v| (Unit::TextStyle(v), 1.)),
        ]
        .into_iter()
        .enumerate()
        {
            let b = c::parse(&s, [0, 2, 1][j]);
            assert_eq!(packed(a.clone()), packed(b), "unit {i} {j} {s:?}");
            counts[j] += a.is_some() as usize;
        }
        let a = code(r::of(id, &StyleValue::Text(s.as_str().into())));
        assert_eq!(a, code(c::relative(id, &s)), "of {i} {id:?} {s:?}");
        counts[3] += (a == 1) as usize;
        let name = if i % 2 == 0 {
            format!("-exact-{}", METRICS[g.n(METRICS.len())].name)
        } else {
            s.clone()
        };
        let m1 = m::named(&name).map(|v| v.name);
        let m2 = METRICS
            .get(k::ks_len_named(name.as_bytes()).unwrap() as usize)
            .map(|v| v.name);
        assert_eq!(m1, m2, "metric {i} {name:?}");
        counts[4] += m1.is_some() as usize;
        let ix = i % METRICS.len();
        let col = COLS[(i / METRICS.len()) % 6];
        let mut numeric = [0.0];
        let answer = k::ks_len_metric(ix as u32, col as u32, true, 1., 1., &mut numeric).unwrap();
        assert_eq!(
            m::number_in(ix, col).map(f32::to_bits),
            answer.then_some(numeric[0].to_bits()),
            "number {i} {ix} {col:?}"
        );
        let v = match i % 6 {
            0 => format!("#{}", g.n(90000)),
            1 => format!("italic {}px/{} {}", g.number(), g.number(), g.text()),
            2 => s.clone(),
            3 => format!(
                "{}{} Family",
                g.number(),
                ["rpx", "Rpx", "reM", "rem", "EM", "px"][g.n(6)]
            ),
            _ => g.text(),
        };
        let a = ty::parts(&v);
        assert_eq!(a, c::parts(&v), "type {i} {v:?}");
        let row = [
            StyleId::FontStyle,
            StyleId::FontWeight,
            StyleId::FontSize,
            StyleId::LineHeight,
            StyleId::FontFamily,
        ][i % 5];
        match (ty::part(row, &v), c::project(5, row, &v)) {
            (Some(StyleValue::Number(a)), Some(StyleValue::Number(b))) => {
                assert!(
                    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                    "numeric projection {i} {v:?} {a} {b}"
                );
            }
            (a, b) => assert_eq!(a, b, "projection {i} {v:?}"),
        }
        let stack = |s: &str| (!s.is_empty()).then_some(s.len() as u16);
        let kind = if i % 2 == 0 { Kind::Type } else { Kind::Family };
        assert_eq!(
            ty::entry(kind, &v, stack),
            c::entry(kind as u32, &v, stack),
            "entry {i} {v:?}"
        );
        counts[5] += a.is_some() as usize;
        let family = ty::family(&v).map_or(u32::MAX, |z| {
            if let StyleValue::Number(n) = z {
                n as u32
            } else {
                panic!()
            }
        });
        assert_eq!(
            family,
            k::ks_len_family(v.as_bytes()).unwrap(),
            "family {i} {v:?}"
        );
        counts[6] += (family != u32::MAX) as usize;
        let members = ty::family_members(&v);
        let actual = c::members(&v);
        assert_eq!(members, actual, "members {i} {v:?}");
        assert_eq!(
            ty::family_key_of(&v),
            actual
                .iter()
                .enumerate()
                .map(|(j, (f, name))| c::key(*f, j != 0, name))
                .collect::<String>(),
            "keys {i} {v:?}"
        );
        assert_eq!(
            ty::family_key_of(&v),
            c::output(|b| k::ks_len_family_key(v.as_bytes(), b).unwrap()),
            "registry key {i} {v:?}"
        );
        counts[7] += (members.len() > 1) as usize;
        let text = g.expr();
        let word = text.as_bytes();
        let row = scale::row(&text);
        assert_eq!(
            row.map(|r| r.name),
            scale::SCALE
                .get(k::ks_len_row(word).unwrap() as usize)
                .map(|r| r.name),
            "scale {i} {text:?}"
        );
        counts[8] += row.is_some() as usize;
        let len = scale::is_length_item(&text);
        assert_eq!(
            len,
            k::ks_len_item(word, false).unwrap(),
            "item {i} {text:?}"
        );
        counts[9] += len as usize;
        let column = c::COLS[i % 6];
        assert_eq!(
            scale::substitute(&text, column),
            Some(c::output(
                |b| k::ks_len_substitute(word, column as u32, b).unwrap()
            )),
            "substitution {i} {text:?} {column:?}"
        );
        assert_eq!(
            scale::evaluate(&text, column).map(f32::to_bits),
            c::evaluate(&text, column, false, false).map(|v| v.0.to_bits()),
            "scale evaluation {i} {text:?}"
        );
        let ids = scale::named_in(&text);
        assert_eq!(ids, c::names(&text), "names {i} {text:?}");
        counts[10] += (!ids.is_empty()) as usize;
        for mode in 0..3 {
            let mut calls = vec![];
            let expected = joined(&text, mode, &mut calls);
            let mut requests = vec![];
            let lookup = |w: &str| {
                requests.push(w.to_string());
                supply(w)
            };
            let got = if mode == 2 {
                c::fold(&text, false, lookup)
            } else {
                c::rewrite(&text, mode == 1, lookup)
            };
            counts[11 + mode as usize] += expected.is_some() as usize;
            assert_eq!(
                (expected, calls),
                (got, requests),
                "rewrite {i} {mode} {text:?}"
            );
        }
        let mut tag = if i < 256 { i as u8 } else { g.n(10) as u8 };
        if tag == 7 && matches!(id, StyleId::FontSize | StyleId::LineHeight) {
            tag = 255
        }
        let mut data = vec![if g.n(9) > 0 { 1 } else { g.n(5) as u8 }, 0];
        data.extend(
            if g.n(12) == 0 {
                g.n(300) as u32
            } else {
                id.bit()
            }
            .to_le_bytes(),
        );
        data.push(tag);
        if matches!(tag, 2 | 4 | 5 | 6) {
            data.push(g.n(14) as u8)
        }
        let bits = if g.n(4) == 0 {
            g.n(u32::MAX as usize) as u32
        } else {
            [
                0,
                0x80000000,
                1f32.to_bits(),
                2f32.to_bits(),
                (-2f32).to_bits(),
                f32::INFINITY.to_bits(),
                f32::NAN.to_bits(),
            ][g.n(7)]
        };
        data.extend(bits.to_le_bytes());
        if g.n(4) == 0 {
            data.truncate(g.n(data.len()))
        }
        let original = wire(&data, id);
        let px = style::ks_length_px(id, &s);
        let got = c::plain(id, &s, false);
        let val = |x: &Result<Option<StyleValue<'_>>, StyleValueError>| match x {
            Ok(Some(StyleValue::Number(n))) => Some(n.to_bits()),
            _ => None,
        };
        assert_eq!(val(&px), val(&got), "pixels {i} {id:?} {s:?}");
        counts[15] += val(&px).is_some() as usize;
        assert_eq!(code(px), code(got), "pixels {i} {id:?} {s:?}");
        let written = [
            "1.5%",
            "0%",
            "AUTO",
            "auto",
            "unset",
            "x",
            "-2%",
            " +4%",
            "Infinity%",
            "1.%",
            "1e-900%",
            "--%",
            "%",
        ][i % 13];
        let written = if i % 3 == 0 {
            written
        } else {
            &arena[numbers.n(arena.len())]
        };
        let a = m::as_written(id, MetricValue::Text(written));
        let b = c::written(id, MetricValue::Text(written));
        assert_eq!(
            format!("{a:?}"),
            format!("{b:?}"),
            "written {i} {id:?} {written:?}"
        );
        counts[16] += matches!(a, Some(StyleValue::Percent(_))) as usize;
        let role = i % 3 != 0;
        let name = format!("Ink-{v}");
        let query = match i % 7 {
            0 => format!(" {name} "),
            1 => name.to_ascii_lowercase(),
            2 => s.clone(),
            3 => name.to_ascii_uppercase(),
            _ => name.clone(),
        };
        let kind = KINDS[(i / 7) % KINDS.len()];
        let _bound = theme::bind(&theme::kinded([(&*name, "#value", role, kind, false)]));
        let named = theme::names(&query);
        let declared = theme::declared(&query).is_some();
        let resolved = theme::resolved(&query, |_| ()).is_some();
        let measured = theme::measure(&query, |_, _| true).is_some();
        let step = |mode, t: &str| {
            k::ks_len_match(
                mode,
                kind as u32,
                role,
                false,
                name.as_bytes(),
                t.as_bytes(),
            )
            .unwrap()
        };
        assert_eq!(
            theme::name_bit(&name),
            k::ks_len_bit(name.as_bytes()).unwrap(),
            "filter {i} {name:?}"
        );
        assert_eq!(named, step(0, &query), "names {i} {name:?} {query:?}");
        assert_eq!(
            declared,
            step(1, query.trim()),
            "declared {i} {name:?} {query:?}"
        );
        assert_eq!(
            resolved,
            step(2, query.trim()),
            "resolved {i} {name:?} {query:?}"
        );
        assert_eq!(
            measured,
            step(3, query.trim())
                || k::ks_len_fallback(step(1, query.trim()), query.trim().as_bytes()).unwrap(),
            "measured {i} {name:?} {query:?}"
        );
        counts[17] += named as usize;
        counts[18] += declared as usize;
        counts[19] += resolved as usize;
        counts[20] += measured as usize;
        counts[14] += (original.0[0] == 1) as usize;
        assert_eq!(original, candidate(&data, id), "wire {i} {id:?} {data:?}");
        if i < 256 {
            let raw = [i as u8];
            if std::str::from_utf8(&raw).is_err() {
                assert_eq!(k::ks_len_parse(0, &raw).unwrap(), u64::MAX);
                assert!(!k::ks_len_parts(&raw, &mut [0; 10]).unwrap());
            }
        }
    }
    println!("{n} {counts:?}");
}
