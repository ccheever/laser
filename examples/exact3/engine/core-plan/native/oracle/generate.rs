// Seeded grammar comparison. All expected answers use the pinned sources.
use exact_core_plan::{native_tables as t, presentation as p};
use exact_plan::{BindingKind, BindingsRow, Opcode, asm::Asm, builder::PlanBuilder};
#[allow(dead_code)]
mod k {
    include!("native/native.rs");
}
mod exact_scene {
    include!("vocabulary.rs");
}
include!("leaves.rs");
mod adapted {
    use super::k;
    include!("commands.rs");
}

fn map_sequences() {
    let mut cases = 0;
    for n in [1000, 4000, 20000] {
        let keys = (0..n)
            .map(|i| format!("target-{i:016x}"))
            .collect::<Vec<_>>();
        let mut reference = CommandTargets::default();
        let mut tested = adapted::CommandTargets::default();
        assert_eq!(tested.is_empty(), reference.is_empty());
        let start = std::time::Instant::now();
        for (i, key) in keys.iter().enumerate() {
            tested.record(key.clone(), i as u32);
        }
        let us = start.elapsed().as_micros();
        let start = std::time::Instant::now();
        for (i, key) in keys.iter().enumerate() {
            reference.record(key.clone(), i as u32);
        }
        println!(
            "map_k_us_{n} {us} map_rust_us_{n} {}",
            start.elapsed().as_micros()
        );
        for key in &keys {
            assert_eq!(tested.resolve(key), reference.resolve(key), "{key}");
            cases += 1;
        }
        let prefix = "a".repeat(65536);
        let mut extra = vec![
            prefix.clone(),
            format!("{prefix}b"),
            format!("{prefix}a"),
            format!("{prefix}\0"),
        ];
        extra.extend(
            [
                "",
                "a",
                "b",
                "a\0",
                "aa",
                "ab",
                "ba",
                "é",
                "🪶",
                "\u{10ffff}",
            ]
            .map(String::from),
        );
        for node in [u32::MAX, 0, 9] {
            for s in &extra {
                reference.record(s.clone(), node);
                tested.record(s.clone(), node);
                assert_eq!(tested.is_empty(), reference.is_empty());
                for k in &extra {
                    assert_eq!(tested.resolve(k), reference.resolve(k), "{s:?} {k:?}");
                    cases += 1;
                }
            }
        }
        for key in keys.iter().rev() {
            assert_eq!(tested.resolve(key), reference.resolve(key), "{key}");
            cases += 1;
        }
    }
    println!("map_lookups {cases}");
}

struct Seed(u64);
impl Seed {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn pick<'a>(&mut self, choices: &'a [&'a str]) -> &'a str {
        choices[self.next() as usize % choices.len()]
    }
}
fn same(a: u32, b: u32) -> bool {
    a == b || (f32::from_bits(a).is_nan() && f32::from_bits(b).is_nan())
}
fn style(s: &str, id: u16) {
    let mut b = PlanBuilder::new(0, 0);
    let mut a = Asm::new();
    a.str(b.str(s));
    let binding = BindingsRow {
        kind: BindingKind::Style,
        id,
        expr: b.code(a),
        written: true,
    };
    b.node(0, None, None, 0, &[binding.clone()], &[], None);
    let mut row = [0; 75];
    let ok = k::cp_presentation_style(id.into(), 1, 0, s.as_bytes(), &[], &mut row).unwrap();
    assert_eq!(ok, p::carries(b.plan(), &binding), "style {id} {s:?}");
    let policies = p::resolve(b.plan());
    let active = k::cp_presentation_styled(false, 0, false, row[3], row[4], false).unwrap();
    assert_eq!(active, !policies.is_empty(), "policy {id} {s:?}");
    if let Some((_, r)) = policies.first() {
        assert_eq!(r.transitions, row[4], "mask {id} {s:?}");
        for (i, t) in r
            .timing
            .iter()
            .chain([&r.layout, &r.background])
            .enumerate()
        {
            let expected = [
                t.duration.to_bits(),
                t.delay.to_bits(),
                t.curve,
                t.x1.to_bits(),
                t.y1.to_bits(),
                t.x2.to_bits(),
                t.y2.to_bits(),
                t.stiffness.to_bits(),
                t.damping.to_bits(),
                t.mass.to_bits(),
            ];
            for (j, &want) in expected.iter().enumerate() {
                let got = row[15 + 10 * i + j];
                assert!(
                    same(got, want),
                    "timing {id} {s:?} {i} {j} {got:x} {want:x}"
                );
            }
        }
    }
}
fn dataset(key: &str, reverse: bool) {
    let mut b = PlanBuilder::new(0, 0);
    let mut a = Asm::new();
    let (x, y) = if reverse {
        ("other", key)
    } else {
        (key, "other")
    };
    a.str(b.str(x));
    a.str(b.str(y));
    a.op(Opcode::NativeProps, &[exact_plan::asm::Arg::U32(1)]);
    let binding = BindingsRow {
        kind: BindingKind::Prop,
        id: 219,
        expr: b.code(a),
        written: true,
    };
    let n = b.node(0, None, None, 0, &[binding], &[], None);
    let text = format!("{x}{y}");
    let end = x.len() as u32;
    let ops = [0, 2, 0, end, 5, 2, end, text.len() as u32, 10, 46, 1, 0];
    let got = k::cp_presentation_has_gesture(&ops, text.as_bytes(), &mut [0; 3]).unwrap();
    assert_eq!(
        got,
        p::has_gesture(b.plan(), &b.plan().node(n)),
        "dataset {x:?} {y:?}"
    );
}
fn refusal(code: u32, input: &str, expected: String) {
    let n = k::cp_native_error(code, input.as_bytes(), &mut []).unwrap() as usize;
    let mut dst = vec![0; n];
    assert_eq!(
        k::cp_native_error(code, input.as_bytes(), &mut dst).unwrap() as usize,
        n
    );
    assert_eq!(
        String::from_utf8(dst).unwrap(),
        expected,
        "error {code} {input:?}"
    );
}
fn mounted(input: &str) {
    let bytes = input.as_bytes();
    let n = bytes.len() as u32;
    let missing = u32::MAX;
    let mut row = [0; 11];
    let yes = 1u64 << 32;
    let lower = input.to_ascii_lowercase();
    for (pos, status, expected) in [
        (1, 57, exact_scene::field_capitalization(&lower)),
        (2, 39, exact_scene::field_keyboard(&lower)),
        (3, 230, exact_scene::field_returnkey(&lower)),
    ] {
        let mut spans = [missing; 14];
        spans[2 * pos] = 0;
        spans[2 * pos + 1] = n;
        row.fill(0);
        let got = k::cp_native_mounted(1, 5, b"text", bytes, &spans, &[0; 4], &mut row).unwrap();
        match expected {
            Ok(value) => assert_eq!((got, row[pos]), (yes, value), "field {status} {input:?}"),
            Err(e) => {
                assert_eq!(got, status as u64, "field {status} {input:?}");
                refusal(status, input, e);
            }
        }
    }
    for (token, status, expected) in [
        (16, 61, closedby_value(input)),
        (32, 279, part_value(input)),
        (2, 40, viewport_cover(input)),
        (
            16,
            266,
            grabber(input)
                .ok_or_else(|| "navigationGrabber needs visible, hidden or auto".to_owned()),
        ),
    ] {
        let spans = match status {
            61 => &[0, n, missing, missing, missing, missing][..],
            266 => &[missing, missing, missing, missing, 0, n][..],
            _ => &[0, n][..],
        };
        let flags = if token == 32 { &[2][..] } else { &[][..] };
        let got = k::cp_native_mounted(token, 5, b"", bytes, spans, flags, &mut row).unwrap();
        match expected {
            Ok(value) => {
                assert_eq!(got, yes, "mounted {status} {input:?}");
                let index = match status {
                    40 => 1,
                    266 => 3,
                    _ => 0,
                };
                assert_eq!(row[index], value, "mounted {status} {input:?}");
            }
            Err(error) => {
                assert_eq!(got, status as u64, "mounted {status} {input:?}");
                refusal(status, input, error);
            }
        }
    }
    assert_eq!(
        k::cp_native_mounted(4, 5, b"", bytes, &[0, n], &[], &mut row).unwrap(),
        yes
    );
    assert_eq!(&row[..3], &[5, 0, n]);
    assert_eq!(
        k::cp_native_tables_admit(
            32,
            70,
            0,
            true,
            b"",
            true,
            bytes,
            &[n],
            b"",
            &[],
            false,
            false,
            0
        )
        .unwrap(),
        exact_scene::native_command(input).is_err() as u32,
        "command {input:?}"
    );
}
fn main() {
    map_sequences();
    let mut g = Seed(0x607a8d44);
    let limit = 1_000_000;
    let mut count = 0;
    let mut invalid = 0;
    let mut rejects = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = format!("x{c}CMD+,");
        assert_eq!(
            k::cp_native_tables_appkit_settings_shortcut(s.as_bytes()).unwrap(),
            t::appkit_settings_shortcut(&s),
            "{s:?}"
        );
        count += 1;
    }
    println!("unicode {count}");
    count = 0;
    for byte in 0..=255u8 {
        for s in [
            vec![byte],
            vec![b'a', byte, b'+'],
            vec![byte, 0x80],
            vec![byte, 0x80, 0x80, 0x80],
        ] {
            if std::str::from_utf8(&s).is_err() {
                assert!(
                    !k::cp_native_tables_appkit_settings_shortcut(&s).unwrap()
                        && !k::cp_native_tables_appkit_window_name(&s).unwrap()
                        && !k::cp_native_tables_is_popover_command(&s).unwrap(),
                    "{s:?}"
                );
                assert_eq!(k::cp_native_autocomplete(&s).unwrap(), 513, "{s:?}");
                assert!(
                    !k::cp_presentation_style(62, 1, 0, &s, &[], &mut [0; 75]).unwrap(),
                    "{s:?}"
                );
                invalid += 1;
            }
        }
    }
    let mut builder = PlanBuilder::new(0, 0);
    let mut asm = Asm::new();
    asm.op(Opcode::None, &[]);
    let expr = builder.code(asm);
    let offset = expr.offset as usize;
    let node = builder.node(
        0,
        None,
        None,
        0,
        &[BindingsRow {
            kind: BindingKind::Prop,
            id: 121,
            expr,
            written: true,
        }],
        &[],
        None,
    );
    let mut plan = builder.plan().clone();
    let binding = exact_plan::BindingsId(0);
    for i in 0..limit {
        // Refreshing compares raw bytes, even for an unrecognized tag.
        let code = if i % 17 == 0 {
            [3, 40]
        } else {
            [i as u8, (i >> 8) as u8]
        };
        plan.code.to_mut()[offset..offset + 2].copy_from_slice(&code);
        assert_eq!(
            k::cp_native_tables_binding_is_refreshing(0, 121, &code).unwrap(),
            t::binding_is_refreshing(&plan, binding),
            "binding {code:?}"
        );
        assert_eq!(
            k::cp_native_tables_node_binds_refreshing(&[121], &[2], &code).unwrap(),
            t::node_binds_refreshing(&plan, &plan.node(node)),
            "node {code:?}"
        );
        let gap = g.pick(&["", " ", "\n", "\t", "\u{85}", "\u{b}", "\0", "\u{2002}"]);
        let mut word = match g.next() % 6 {
            0 => format!(
                "{}+{}{}{}",
                g.pick(&["Meta", "COMMAND", "cmd", "Ctrl", "cmd+", ""]),
                g.pick(&[",", "comma", "COMMA", "x", ""]),
                gap,
                i
            ),
            1 => format!("window-{}{}", i, g.pick(&["", "0", "_", "\0", "!"])),
            2 => format!(
                "{}{}",
                g.pick(&["HiDe", "close", "show", "toggle", ""]),
                g.pick(&["", "-POPOVER", "-popover", "-popoverx"])
            ),
            3 => format!("{i}{gap}cmd+,"),
            4 => g
                .pick(&[
                    "alertdialog",
                    "Alertdialog",
                    "hide",
                    "HiDE",
                    "_",
                    "window-",
                    "",
                ])
                .to_string(),
            _ => format!(
                "{}{}",
                char::from_u32(g.next() % 0x110000).unwrap_or('?'),
                i
            ),
        };
        if i % 1024 == 0 {
            word.push_str(&"X".repeat(4096));
        }
        let s = word.as_bytes();
        assert_eq!(
            [
                k::cp_native_tables_appkit_settings_shortcut(s).unwrap(),
                k::cp_native_tables_appkit_window_name(s).unwrap(),
                k::cp_native_tables_is_alertdialog_role(s).unwrap(),
                k::cp_native_tables_is_popover_command(s).unwrap(),
                k::cp_native_tables_is_popover_hide_action(s).unwrap()
            ],
            [
                t::appkit_settings_shortcut(&word),
                t::appkit_window_name(&word),
                t::is_alertdialog_role(&word),
                t::is_popover_command(&word),
                t::is_popover_hide_action(&word)
            ],
            "{word:?}"
        );
        let choices = [
            "none",
            "closerequest",
            "any",
            "auto",
            "visible",
            "hidden",
            "title",
            "message",
            "actions",
            "contain",
            "cover",
            "toggle-popover",
            "close",
            "show-modal",
            "request-close",
            "OFF",
            "words",
            "email",
            "next",
            "enter",
            "text",
        ];
        mounted(if i % 2 == 0 {
            choices[(i / 2) % choices.len()]
        } else {
            &word
        });
        let mut map = CommandTargets::default();
        let mut tested = adapted::CommandTargets::default();
        for n in [g.next(), g.next()] {
            map.record(word.clone(), n);
            tested.record(word.clone(), n);
            assert_eq!(tested.resolve(&word), map.resolve(&word), "{word:?}");
            assert_eq!(tested.resolve("other"), map.resolve("other"), "{word:?}");
        }
        let input = format!(
            "{}{}{}{}{}{}",
            g.pick(&["", "section-a ", "section- ", "section-ß "]),
            g.pick(&["", "shipping ", "billing ", "bad "]),
            g.pick(&["", "home ", "", "work ", "pager "]),
            g.pick(&[
                "off",
                "on",
                "Email",
                "TEL",
                "tel-local",
                "username",
                "impp",
                "cc-number",
                "",
                "name",
                "wrong"
            ]),
            gap,
            g.pick(&["", "webauthn", "", "", " off"])
        );
        let expected = match autocomplete(&input) {
            Ok((v, off)) => v.unwrap_or(255) | ((off as u32) << 8),
            Err(e) if e.starts_with("autocomplete") => 513,
            Err(_) => 514,
        };
        let got = k::cp_native_autocomplete(input.as_bytes()).unwrap();
        assert_eq!(got, expected, "autocomplete {input:?}");
        if got > 256 {
            refusal(got, &input, autocomplete(&input).unwrap_err());
            rejects += 1;
        }
        let mut spans = [u32::MAX; 14];
        spans[8] = 0;
        spans[9] = input.len() as u32;
        let mut row = [0; 11];
        row[4] = 88;
        let status =
            k::cp_native_field(b"text", input.as_bytes(), &spans, false, 0, &mut row).unwrap();
        if expected > 256 {
            assert_eq!(status, expected, "{input:?}");
        } else {
            assert_eq!(
                (status, row[4], row[5], row[6]),
                (
                    0,
                    if expected == 255 { 88 } else { expected & 255 },
                    expected >> 8,
                    expected >> 8
                ),
                "{input:?}"
            );
        }
        let num = (g.next() % 10001) as i32 - 5000;
        let height = format!(
            "{}{}{}{}{}",
            g.pick(&["", "medium ", "fit-content ", "50% ", "1 "]),
            num,
            g.pick(&["", "%", "e2", "px", ".5"]),
            gap,
            g.pick(&["", "medium", "large", "100%"])
        );
        let valid = exact_schema::detents::validate(&height).is_ok();
        assert_eq!(
            k::cp_check_sheet(
                72,
                true,
                true,
                false,
                true,
                &[],
                &[],
                true,
                height.as_bytes(),
                &[height.len() as u32]
            )
            .unwrap(),
            if valid { 0 } else { 2 },
            "detent {height:?}"
        );
        let angle = format!(
            "{}{}{}{}",
            g.pick(&["", "X ", "y ", "z ", "0 0 -1 ", "0 0 0 ", "1 -1 3 "]),
            num,
            g.pick(&["", ".3", "e2", ".0", "e100"]),
            g.pick(&[
                "",
                "turn",
                "rad",
                "grad",
                "DEG",
                "deg",
                "deg y",
                "turn 1 0 0"
            ])
        );
        let exp = exact_schema::rotation::parse(&angle);
        let mut r = [0; 75];
        let ok = k::cp_presentation_style(62, 1, 0, angle.as_bytes(), &[], &mut r).unwrap();
        assert_eq!(ok, exp.is_some(), "rotation {angle:?}");
        if let Some(([x, y, z], a)) = exp {
            assert_eq!(
                r[11..15],
                [x, y, z, a].map(f32::to_bits),
                "rotation {angle:?}"
            );
        }
        let list = format!(
            "{} {}{} {}{}",
            g.pick(&[
                "height",
                "translate",
                "opacity",
                "layout",
                "all",
                "none",
                "color",
                "scale",
                "background-color"
            ]),
            num,
            g.pick(&["ms", "ms", "s", "s", "xx"]),
            g.pick(&[
                "",
                "linear",
                "ease-out",
                "cubic-bezier(0.1,-2,0.3,1)",
                "steps(1)",
                "linear(0, 1)",
                "-exact-spring()",
                "-exact-spring(100, 10, 1)",
                "ease-in"
            ]),
            g.pick(&[
                "",
                ", opacity 1s",
                ",",
                "\n",
                ", translate 1s 2ms",
                "",
                ", scale 0s"
            ])
        );
        let list = match i % 1024 {
            0 | 1 => vec!["all 0.1s linear"; 8 + i % 2].join(", "),
            2 => word.clone(),
            _ => list,
        };
        style(&list, if i % 2 == 0 { 76 } else { 143 });
        dataset(if i % 4 == 0 { "exact-gesture" } else { &word }, i % 3 == 0);
        count += 1;
    }
    assert!(count >= 1_000_000 && rejects > 0 && rejects < count);
    println!("generated {count} invalid_utf8 {invalid} autocomplete_refused {rejects}");
    println!("{count}/{count} passed");
}
