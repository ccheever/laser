// Differential only. Link the pinned, unmodified syntax rlib and the native K ABI.
use contract_syntax::{self as cs, Attr, Expr, RefinementTarget as T, Span, state};
use std::collections::{BTreeMap, BTreeSet};
#[allow(dead_code)]
mod k {
    include!(env!("TREE_ABI"));
}
#[allow(dead_code)]
mod loan {
    use super::{Attr, Expr};
    include!("adapter/packed.rs");
    include!("adapter/controls.rs");
    pub(super) fn args(attrs: &[Attr]) -> (Vec<u8>, Vec<u32>) {
        control_args(attrs)
    }
    pub(super) fn pos(e: &Expr) -> (u32, &[u8]) {
        position(e)
    }
}

const SEED: u64 = 0xc574_b7ee_a7d3_1029;
const NONE: u32 = u32::MAX;
const TYPES: [&str; 11] = [
    "checkbox",
    "radio",
    "file",
    "range",
    "date",
    "time",
    "datetime-local",
    "select",
    "iframe",
    "field",
    "markdown",
];
struct Gen(u64);
impl Gen {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn pick<'a>(&mut self, words: &[&'a str]) -> &'a str {
        words[self.roll(words.len())]
    }
    fn word(&mut self) -> String {
        match self.roll(12) {
            0 => String::new(),
            1 => self.pick(&["a", "Z", "0"]).repeat(63 + self.roll(3)),
            2 => self
                .pick(&["Ok", "Pending", "Failed", "Idle", "ok", "Ok\0"])
                .into(),
            3 => self.pick(&TYPES).into(),
            4 => self
                .pick(&[
                    "RESET", "Button", "submit", "IMAGE", "password", "text", "none", "NONE",
                ])
                .into(),
            5 => self
                .pick(&["document", "multiple", "switch", "Switch"])
                .into(),
            6 => state::STATES[self.roll(state::STATES.len())].into(),
            _ => (0..self.roll(22))
                .map(|_| match self.roll(8) {
                    0 => 'é',
                    1 => '🦊',
                    2 => '\n',
                    3 => ' ',
                    _ => self.roll(128) as u8 as char,
                })
                .collect(),
        }
    }
    fn expr(&mut self, p: Span, s: &str) -> Expr {
        let mut e = if self.roll(5) == 0 {
            Expr::None(p)
        } else {
            Expr::Str(s.into(), p)
        };
        for _ in 0..self.roll(6) {
            let other = Expr::Str(self.word(), p);
            let unit = Box::new(Expr::None(p));
            e = match self.roll(5) {
                0 => Expr::Let {
                    name: self.word(),
                    value: Box::new(other),
                    body: Box::new(e),
                    span: p,
                },
                1 => Expr::Match {
                    subject: unit,
                    var: self.word(),
                    some: Box::new(other),
                    none: Box::new(e),
                    span: p,
                },
                2 => Expr::EnumMatch {
                    subject: unit,
                    outcome: None,
                    arms: [e, other]
                        .into_iter()
                        .take(self.roll(3))
                        .map(|body| cs::EnumMatchArm {
                            pattern: cs::MatchPattern::Wildcard,
                            body,
                            span: p,
                        })
                        .collect(),
                    span: p,
                },
                3 => Expr::Ternary(unit, Box::new(e), Box::new(other), p),
                _ => Expr::Ternary(unit, Box::new(other), Box::new(e), p),
            };
        }
        e
    }
}
fn pack<'a>(words: impl IntoIterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let ends = words
        .into_iter()
        .map(|s| {
            data.extend(s.as_bytes());
            data.len() as u32
        })
        .collect();
    (data, ends)
}
fn code(s: Option<&str>) -> u32 {
    s.map_or(NONE, |w| TYPES.iter().position(|v| *v == w).unwrap() as u32)
}
fn run() {
    let mut g = Gen(SEED);
    let mut counts = BTreeMap::new();
    let p = Span::point(1, 1);
    let mut file = cs::parse("component App:\n  view:\n    text \"hi\"\n").unwrap();
    let mut component = file.components.remove(0);
    let mut invalid = 0u32;
    for i in 0..1_000_000 {
        let before = g.0;
        let (a, b, c) = (g.word(), g.word(), g.word());
        let (x, y, z) = (a.as_bytes(), b.as_bytes(), c.as_bytes());
        macro_rules! check {
            ($entry:ident,$got:expr,$want:expr,$input:expr) => {{
                assert_eq!(
                    $got,
                    $want,
                    "{} case {} seed {:#x} input {:?}",
                    stringify!($entry),
                    i,
                    before,
                    $input
                );
                *counts.entry(stringify!($entry)).or_insert(0u32) += 1;
            }};
        }
        let mut dst = [0u8; 2048];
        macro_rules! format_check {
            ($entry:ident,$call:expr,$expected:expr,$input:expr) => {{
                let n = $call.unwrap() as usize;
                let expected = $expected;
                check!($entry, dst.get(..n), Some(expected.as_bytes()), $input);
            }};
        }
        let key = match g.roll(4) {
            0 => format!(":{} {}", g.pick(&state::STATES), b),
            1 => format!(":{a} {b}"),
            2 => format!("::{a}\t{b}"),
            _ => a.clone(),
        };
        check!(
            cs_state_of,
            k::cs_state_of(key.as_bytes()).unwrap(),
            state::state_of(&key).map_or(NONE, |(s, _)| s.len() as u32 + 1),
            key
        );
        format_check!(
            cs_state_attr,
            k::cs_state_attr(x, y, &mut dst),
            state::state_attr(&a, &b),
            (&a, &b)
        );
        format_check!(
            cs_part_attr,
            k::cs_part_attr(x, y, &mut dst),
            cs::part_attr(&a, &b),
            (&a, &b)
        );
        let mut bytes = x.to_vec();
        let pos = g.roll(bytes.len() + 1);
        bytes.insert(pos, i as u8);
        let partner = match g.roll(4) {
            0 => x,
            1 => y,
            2 => &bytes[1..],
            _ => &bytes[..bytes.len() - 1],
        };
        check!(
            cs_one_spelling_edit,
            k::cs_one_spelling_edit(&bytes, partner).unwrap(),
            cs::one_spelling_edit(&bytes, partner),
            (&bytes, partner)
        );
        let valid = std::str::from_utf8(&bytes).is_ok();
        invalid += u32::from(!valid);
        let mut lens = [99; 5];
        let tag = if i % 7 == 0 { (i / 7) % 256 } else { 0 };
        let ok = k::cs_tree_load(
            &[0, tag, bytes.len() as u32],
            &[],
            &[],
            &bytes,
            &mut [],
            &mut [],
            &mut [0; 2],
            &mut [0],
            &mut [],
            &mut dst,
            &mut lens,
        )
        .unwrap();
        check!(cs_tree_load, ok, valid && tag == 0, (tag, &bytes));
        if ok {
            assert_eq!(&dst[..bytes.len()], bytes);
            assert_eq!(lens, [0, 0, 1, 0, bytes.len() as u32]);
        } else {
            assert_eq!(lens, [99; 5]);
        }
        if !valid {
            assert_eq!(k::cs_state_of(&bytes).unwrap(), NONE);
            assert_eq!(
                k::cs_suggestion(&bytes, x, &[x.len() as u32]).unwrap(),
                NONE
            );
        }
        let upper = a.to_ascii_uppercase();
        let lower = a.to_ascii_lowercase();
        let edited = format!("{a}x");
        let words: Vec<&str> = (0..g.roll(8))
            .map(|_| g.pick(&[&a, &b, &c, &upper, &lower, &edited, ""]))
            .collect();
        let (data, ends) = pack(words.iter().copied());
        let expected = cs::suggestion(&a, words.iter().copied());
        let found = k::cs_suggestion(x, &data, &ends).unwrap();
        check!(
            cs_suggestion,
            words.get(found as usize).copied(),
            expected,
            (&a, &words)
        );
        if expected.is_none() {
            assert_eq!(found, NONE);
        } else {
            assert_eq!(
                found,
                words.iter().rposition(|w| Some(*w) == expected).unwrap() as u32
            );
        }
        let mut second = false;
        let stream = 'outer: loop {
            let mut prev: Option<&str> = None;
            for word in words.iter().copied().map(Some).chain([None]) {
                match k::cs_suggestion_step(
                    x,
                    word.unwrap_or_default().as_bytes(),
                    prev.unwrap_or_default().as_bytes(),
                    second,
                    prev.is_some(),
                    word.is_none(),
                )
                .unwrap()
                {
                    0 => (),
                    1 => prev = word,
                    2 => break 'outer None,
                    3 => {
                        assert!(!second);
                        second = true;
                        continue 'outer;
                    }
                    4 => break 'outer prev,
                    _ => panic!("case {i} {words:?}"),
                }
            }
            panic!("unterminated {i} {words:?}")
        };
        check!(cs_suggestion_step, stream, expected, (&a, &words));
        check!(
            cs_outcome_variant_from_name,
            k::cs_outcome_variant_from_name(x).unwrap(),
            cs::OutcomeVariant::from_name(&a).map_or(NONE, |v| v as u32),
            a
        );
        let tag = g.pick(&["scroll", "input", "select", "textarea", "iframe", &b]);
        let value = if g.roll(2) == 0 {
            Expr::Ident(a.clone(), p)
        } else {
            Expr::Str(a.clone(), p)
        };
        let (variant, word) = loan::pos(&value);
        let t = tag.as_bytes();
        check!(
            cs_is_scroll_document,
            k::cs_is_scroll_document(t, variant, word).unwrap(),
            cs::is_scroll_document(tag, &value),
            (tag, &value)
        );
        check!(
            cs_is_input_switch,
            k::cs_is_input_switch(t, variant, word).unwrap(),
            cs::is_input_switch(tag, &value),
            (tag, &value)
        );
        check!(
            cs_is_input_multiple,
            k::cs_is_input_multiple(t, variant, word).unwrap(),
            cs::is_input_multiple(tag, &value),
            (tag, &value)
        );
        check!(
            cs_edits_text,
            k::cs_edits_text(x).unwrap(),
            cs::edits_text(Some(&a)),
            a
        );
        let attrs: Vec<_> = (0..g.roll(5))
            .map(|_| Attr {
                name: g.pick(&["type", "markup", "Type", &c]).into(),
                value: if g.roll(4) == 0 {
                    Expr::None(p)
                } else {
                    Expr::Str(g.pick(&[&a, &b, "none", "radio", "time"]).into(), p)
                },
                span: p,
                written: true,
            })
            .collect();
        let (d, fields) = loan::args(&attrs);
        check!(
            cs_input_control,
            k::cs_input_control(t, &d, &fields).unwrap(),
            code(cs::input_control(tag, &attrs)),
            (tag, &attrs)
        );
        check!(
            cs_payload_control,
            k::cs_payload_control(t, &d, &fields).unwrap(),
            code(cs::payload_control(tag, &attrs)),
            (tag, &attrs)
        );
        let e = g.expr(p, &a);
        let mut v = loan::View::default();
        let root = v.control(&e);
        let mut scratch = vec![0; root as usize + 1];
        let bad = k::cs_unsupported_input_type(
            root,
            &v.rows,
            &v.cells,
            &v.ranges,
            &v.edges,
            &v.bytes,
            &mut scratch,
        )
        .unwrap();
        check!(
            cs_unsupported_input_type,
            bad,
            cs::unsupported_input_type(&e).map_or(NONE, |s| v
                .strings
                .iter()
                .position(|&w| std::ptr::eq(w, s))
                .unwrap() as u32),
            e
        );
        check!(
            cs_text_input_type,
            k::cs_text_input_type(
                root,
                &v.rows,
                &v.cells,
                &v.ranges,
                &v.edges,
                &v.bytes,
                &mut scratch
            )
            .unwrap(),
            cs::text_input_type(&e) as u32,
            e
        );
        let which = g.roll(7);
        let target = match which {
            0 => T::ShapeField {
                shape: a.clone(),
                field: b.clone(),
            },
            1 => T::Prop {
                component: a.clone(),
                prop: b.clone(),
            },
            2 => T::State {
                component: a.clone(),
                state: b.clone(),
            },
            3 => T::FnParam {
                func: a.clone(),
                param: b.clone(),
            },
            4 => T::FnRet { func: a.clone() },
            5 => T::ActionParam {
                component: a.clone(),
                action: b.clone(),
                param: c.clone(),
            },
            _ => T::Data { name: a.clone() },
        };
        format_check!(
            cs_refinement_target_describe,
            k::cs_refinement_target_describe(which as u32, x, y, z, &mut dst),
            target.describe(),
            target
        );
        file.components.resize(words.len(), component.clone());
        for (comp, name) in file.components.iter_mut().zip(&words) {
            comp.name = name.to_string();
        }
        format_check!(
            cs_file_unknown_component_message,
            k::cs_file_unknown_component_message(x, &data, &ends, &mut dst),
            file.unknown_component_message(&a),
            (&a, &words)
        );
        component.name = a.clone();
        component.persist = words
            .iter()
            .map(|w| cs::Persist {
                name: w.to_string(),
                span: p,
            })
            .collect();
        check!(
            cs_component_persists,
            k::cs_component_persists(x, &data, &ends).unwrap(),
            component.persists(&a),
            (&a, &words)
        );
        let split = g.roll(words.len() + 1);
        component.props = words[..split]
            .iter()
            .map(|w| cs::Param {
                name: w.to_string(),
                ty: None,
                span: p,
            })
            .collect();
        let args: Vec<_> = words[split..]
            .iter()
            .map(|w| Attr {
                name: w.to_string(),
                value: Expr::None(p),
                written: true,
                span: p,
            })
            .collect();
        format_check!(
            cs_component_missing_props_message,
            k::cs_component_missing_props_message(x, &data, &ends, split as u32, &mut dst),
            component.missing_props_message(&args),
            (&a, &words, split)
        );
        let keys: BTreeSet<_> = words
            .iter()
            .map(|&w| (w, g.pick(&[&a, &b, &c, ""])))
            .collect();
        let (raw, offsets) = pack(keys.iter().flat_map(|&(u, v)| [u, v]));
        let pos = |n: Option<usize>| n.map_or(NONE, |i| i as u32);
        check!(
            cs_file_prop_default,
            k::cs_file_prop_default(&raw, &offsets, x, y).unwrap(),
            pos(keys.iter().position(|&(u, v)| u == a && v == b)),
            (&a, &b, &keys)
        );
        let routes: BTreeSet<_> = words.iter().copied().collect();
        let (raw, offsets) = pack(routes.iter().flat_map(|&s| [s, ""]));
        check!(
            cs_file_route_static_pages,
            k::cs_file_route_static_pages(&raw, &offsets, x).unwrap(),
            pos(routes.iter().position(|&s| s == a)),
            (&a, &routes)
        );
        let left: BTreeSet<_> = words[..split].iter().copied().collect();
        let right: BTreeSet<_> = words[split..].iter().copied().collect();
        let merged: BTreeMap<_, _> = left.iter().chain(&right).copied().zip(0u32..).collect();
        let expected: Vec<_> = merged.values().copied().collect();
        let (raw, offsets) = pack(left.iter().chain(&right).copied());
        let mut order = [NONE; 8];
        let n = k::cs_tree_merge_map(&raw, &offsets, left.len() as u32, &mut order).unwrap();
        check!(
            cs_tree_merge_map,
            order.get(..n as usize),
            Some(expected.as_slice()),
            (&left, &right)
        );
        order.fill(NONE);
        let n = k::cs_v_next_syntax_extend(
            14,
            left.len() as u32,
            right.len() as u32,
            &raw,
            &offsets,
            &mut order,
        )
        .unwrap();
        check!(
            cs_v_next_syntax_extend,
            order.get(..n as usize),
            Some(expected.as_slice()),
            (&left, &right)
        );
        let ids: Vec<_> = (0..words.len()).map(|_| g.roll(32) as u32).collect();
        let mut sorted = ids[..split].to_vec();
        let suffix = &ids[split..];
        let mut scratch = [0; 8];
        assert!(k::cs_tree_order_sources(&mut sorted, &mut scratch).unwrap());
        let mut rust = ids[..split].to_vec();
        rust.sort_unstable();
        check!(cs_tree_order_sources, sorted, rust, ids);
        let expected = suffix
            .iter()
            .find(|v| rust.contains(v))
            .copied()
            .map_or(1u64 << 32, u64::from);
        check!(
            cs_name_spans_extend,
            k::cs_name_spans_extend(&sorted, suffix).unwrap(),
            expected,
            (&ids, split)
        );
        let mut spans: BTreeSet<_> = BTreeSet::new();
        for _ in &words {
            spans.insert(Span::at(
                g.roll(3) as u32,
                g.roll(4) as u32,
                g.roll(6) as u32,
                g.roll(4) as u32,
            ));
        }
        let fields = |s: &Span| [s.line, s.col, s.end_col, s.source_id];
        let query = if !spans.is_empty() && g.roll(2) == 0 {
            *spans.iter().nth(g.roll(spans.len())).unwrap()
        } else {
            Span::at(1, 2, 5, g.roll(4) as u32)
        };
        let flat = spans.iter().flat_map(fields).collect::<Vec<_>>();
        check!(
            cs_name_spans_name,
            k::cs_name_spans_name(&flat, &fields(&query)).unwrap(),
            pos(spans.iter().position(|s| *s == query)),
            (&spans, query)
        );
    }
    println!("seed {SEED}");
    println!("invalid_utf8 {invalid}");
    for (name, n) in counts {
        println!("{name} {n}");
    }
}
fn main() {
    growth();
    run();
}

// Repeat the audit's disjoint sizes. Timing is descriptive, never a pass threshold.
fn growth() {
    use std::{hint::black_box, time::Instant};
    for n in [2000, 10000, 30000] {
        let left: Vec<u32> = (0..n).collect();
        let right: Vec<u32> = (n..2 * n).collect();
        let mut shuffled = right.clone();
        let mut g = Gen(SEED);
        for i in 1..shuffled.len() {
            shuffled.swap(i, g.roll(i + 1));
        }
        let mut samples = [0u128; 11];
        for sample in &mut samples {
            let start = Instant::now();
            assert_eq!(
                k::cs_name_spans_extend(black_box(&left), black_box(&right)).unwrap(),
                1u64 << 32
            );
            *sample = start.elapsed().as_nanos();
        }
        samples.sort();
        let mut ids = left.clone();
        let mut tmp = vec![0; ids.len()];
        ids.reverse();
        let start = Instant::now();
        assert!(k::cs_tree_order_sources(&mut ids, &mut tmp).unwrap());
        assert_eq!(
            k::cs_name_spans_extend(&ids, &shuffled).unwrap(),
            1u64 << 32
        );
        let unordered = start.elapsed().as_nanos();
        assert_eq!(ids, left);
        println!("growth_{n}_ordered_ns {}", samples[5]);
        println!("growth_{n}_unordered_ns {unordered}");
    }
}
