// Differential exercise of the forwarding modules and the pinned Rust functions.
#![allow(dead_code)]
use contract_lower::tags;
use contract_syntax::Span;
use exact_kernel_style::StyleId;
use std::cell::Cell;

mod cl_ffi {
    include!("instrumented.rs");
}
mod candidate_error;
mod candidate_identity;
mod candidate_style_names;
mod candidate_warning_rank;
mod style_names;
use candidate_error as error;
use candidate_error::LowerError;
use candidate_style_names as styles;
use candidate_warning_rank as warnings;
use contract_lower::warning_rank as reference;
#[path = "error.rs"]
mod reference_error;

thread_local! {
    static SKIP: Cell<usize> = const { Cell::new(usize::MAX) };
    static SEEN: Cell<u64> = const { Cell::new(0) };
}
fn skip(index: usize) -> bool {
    SKIP.get() == index
}
fn called(index: usize) {
    SEEN.set(SEEN.get() | (1 << index));
}

fn control() {
    assert_eq!(
        candidate_identity::compiler_identity(),
        contract_lower::compiler_identity()
    );
    let span = Span::default();
    let a = error::err::<()>("a", "first", span).unwrap_err();
    let b = error::err_one("lower-header-nested", "second", span).remove(0);
    assert_eq!(
        a.to_string(),
        reference_error::err::<()>("a", "first", span)
            .unwrap_err()
            .to_string()
    );
    let mut list = error::merge_refusals(vec![a.clone()], vec![b.clone()], 2);
    assert_eq!(list, [a.clone(), b.clone()]);
    warnings::keep_first(&mut list);
    assert_eq!(list, [b.clone(), a.clone()]);
    list.push(b.clone());
    assert_eq!(error::distinct_errors(list, 2), [b, a]);
    assert_eq!(
        error::operand::<u16>(123, span, |_| unreachable!()).unwrap(),
        123
    );
    for start in [42, u16::MAX] {
        let (mut x, mut y) = (start, start);
        assert_eq!(
            error::next_local(&mut x, span).map_err(|e| e.message),
            reference_error::next_local(&mut y, span).map_err(|e| e.message)
        );
        assert_eq!(x, y);
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.next() % values.len()]
    }
    fn compose(&mut self, words: &[&str], count: usize) -> String {
        let mut s = String::new();
        for _ in 0..count {
            s.push_str(self.pick(words));
        }
        s
    }
}

fn main() {
    use StyleId::*;
    if let Some(arg) = std::env::args().nth(1) {
        SKIP.set(arg.parse().unwrap());
    }
    control();
    let mut rng = Rng(0x1081_1116_1245);
    let mut samples = 0;
    let mut rejected = 0;
    for i in 0..if SKIP.get() == usize::MAX {
        1_000_000
    } else {
        128
    } {
        let mut word = rng.pick(style_names::RENAMED_TOKENS).0.to_owned();
        if rng.next() & 1 == 1 {
            word.make_ascii_uppercase();
        }
        let style = style_names::STYLE_NAMES[rng.next() % style_names::STYLE_NAMES.len()].0;
        let pieces = [
            "", "#", "-", "_", "9", " ", "(", ")", "url(", "URL(url(", ",", "\n", "\0", "é", "🦊",
            &word, style,
        ];
        let count = rng.next() % 9;
        let mut value = rng.compose(&pieces, count);
        if i % 3 == 0 {
            value.push_str(&word);
            value.push_str(rng.pick(&pieces));
        }
        if i % 65536 == 0 {
            value.push_str(&" ".repeat(u16::MAX.into()));
        }
        let name = if i % 2 == 0 { style } else { &value };
        let row = rng.pick(&[
            CornerShape,
            TextDecorationLine,
            Transition,
            LayoutTransition,
            AnimationTimeline,
            FontFamily,
            PressScale,
            PressOpacity,
            GridRow,
        ]);
        let rows = [row, rng.pick(&StyleId::ALL), rng.pick(&StyleId::ALL)];
        let rows = &rows[..rng.next() % 4];
        let bits = f64::from_bits(rng.next() as u64);
        let n = rng.pick(&[bits, -0.0, 0.0, 1.0, f64::NAN, f64::INFINITY, -1.0]);
        assert_eq!(
            styles::lookup(name),
            style_names::lookup(name),
            "{i} {name:?}"
        );
        assert_eq!(
            styles::renamed_token(&value, rows),
            style_names::renamed_token(&value, rows),
            "{i} {value:?} {rows:?}"
        );
        assert_eq!(
            styles::press_refusal(rows, n, name),
            style_names::press_refusal(rows, n, name),
            "{i} {name:?} {n:?} {rows:?}"
        );

        let id = rng.pick(&[
            "lower-symbol-platform",
            "lower-colour-one-scheme",
            "forma-unreachable",
            "style-undrawn",
            "lower-symbol-alias",
            "lower-header-unplaced",
            &value,
        ]);
        let parts = [
            "these ",
            " ships ",
            "web (",
            ") and ",
            ", where it is blank",
            " blank on web too",
            " warning [",
            "] ",
            " tokens ",
            " colours ",
            "each line above says how to repair it",
            " (each token's line says its own repair)",
            ":",
            "42",
            "\n",
            "\0",
            "🦊",
            &value,
        ];
        let count = rng.next() % 10;
        let message = rng.compose(&parts, count);
        macro_rules! compare {
            ($f:ident) => {
                assert_eq!(
                    warnings::$f(id, &message),
                    reference::$f(id, &message),
                    "{i} {id:?} {message:?}"
                );
            };
        }
        compare!(web_only);
        compare!(rank);
        compare!(one_scheme_site);
        compare!(one_scheme_close);
        assert_eq!(
            warnings::information(id),
            reference::information(id),
            "{i} {id:?}"
        );
        let sites: Vec<_> = (0..=rng.next() % 5)
            .map(|_| rng.compose(&parts, 4))
            .collect();
        assert_eq!(
            warnings::one_scheme_line(&message, &sites),
            reference::one_scheme_line(&message, &sites),
            "{i} {message:?} {sites:?}"
        );
        // Rust str parameters exclude ill-formed byte sequences. Check the
        // raw K boundary against Rust's UTF-8 rejection separately.
        let mut bytes = message.into_bytes();
        bytes.push(i as u8);
        if SKIP.get() == usize::MAX && std::str::from_utf8(&bytes).is_err() {
            assert_eq!(
                cl_ffi::cl_style_names_lookup(&bytes).unwrap(),
                u32::MAX,
                "{i} {bytes:?}"
            );
            assert_eq!(
                cl_ffi::cl_style_names_renamed_token(&bytes, &[]).unwrap(),
                u32::MAX,
                "{i} {bytes:?}"
            );
            assert_eq!(
                cl_ffi::cl_press_refusal(&[], n, &bytes, &mut []).unwrap(),
                u32::MAX,
                "{i} {bytes:?}"
            );
            assert_eq!(
                cl_ffi::cl_warning_rank_rank(id.as_bytes(), &bytes).unwrap(),
                u32::MAX,
                "{i} {id:?} {bytes:?}"
            );
            rejected += 1;
        }
        samples += 1;
    }
    assert_eq!(SEEN.get(), (1 << cl_ffi::ENTRIES) - 1, "adapter skipped K");
    println!(
        "{samples} generated cases per text entry, {rejected} invalid byte cases, seed 0x108111161245"
    );
}
