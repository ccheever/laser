use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! checker {
    ($lib:ident,$f:expr) => {{
        |_| {
            let (result, holes) = $lib::check_all_with_holes(black_box($f), false, |_| false, None);
            let n = holes.len() as u64;
            let _ = black_box((result, holes));
            n
        }
    }};
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode.starts_with("checker") {
        let f=contract_syntax::parse("component App:\n  state msg: string = \"hi\"\n  state count: number = 2\n  state draft = ?\n  action step:\n    count = count + ?\n  view:\n    text(?)\n").unwrap();
        let (a, x) = contract_types::check_all_with_holes(&f, false, |_| false, None);
        let (b, y) = adapted::check_all_with_holes(&f, false, |_| false, None);
        assert_eq!(x.len(), 3);
        assert_eq!(format!("{x:?}"), format!("{y:?}"));
        assert_eq!(
            format!("{:?}", a.err().unwrap()),
            format!("{:?}", b.err().unwrap())
        );
        sample(&mode, checker!(contract_types, &f), checker!(adapted, &f));
        return;
    }
    #[cfg(not(joined))]
    {
        if mode == "scope" {
            let a = original::sample_scope();
            let b = adapted::sample_scope();
            assert_eq!(a(), b());
            assert_eq!(a().0.len(), 56);
            sample(
                &mode,
                |_| black_box(a()).1.len() as u64,
                |_| black_box(b()).1.len() as u64,
            );
            return;
        }
        let a = original::HoleInfo {
            context: "press λ".into(),
            expected: "action(number, User)".into(),
            candidates: vec!["add".into(), "reset".into(), "onPress".into()],
            in_scope: vec![
                ("α".into(), "List<Pair<A, B>>".into()),
                ("add".into(), "action(number, User)".into()),
                ("reset".into(), "action()".into()),
                ("onPress".into(), "action(number, User)".into()),
            ],
        };
        let b = adapted::HoleInfo {
            context: a.context.clone(),
            expected: a.expected.clone(),
            candidates: a.candidates.clone(),
            in_scope: a.in_scope.clone(),
        };
        let msg = a.format_message();
        assert_eq!(msg, b.format_message());
        assert_eq!(a, original::HoleInfo::from_message(&msg).unwrap());
        assert_eq!(b, adapted::HoleInfo::from_message(&msg).unwrap());
        if mode == "format" {
            sample(
                &mode,
                |_| black_box(black_box(&a).format_message()).len() as u64,
                |_| black_box(black_box(&b).format_message()).len() as u64,
            );
        } else {
            assert_eq!(mode, "parse");
            sample(
                &mode,
                |_| {
                    black_box(original::HoleInfo::from_message(black_box(&msg)))
                        .unwrap()
                        .in_scope
                        .len() as u64
                },
                |_| {
                    black_box(adapted::HoleInfo::from_message(black_box(&msg)))
                        .unwrap()
                        .in_scope
                        .len() as u64
                },
            );
        }
    }
}
fn sample(_name: &str, stock: impl Fn(usize) -> u64, adapted: impl Fn(usize) -> u64) {
    let arms: [&dyn Fn(usize) -> u64; 3] = [&stock, &stock, &adapted];
    for j in 0..4 {
        assert_eq!(stock(j), adapted(j));
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for k in 0..if cfg!(trace) {
                4
            } else if _name.starts_with("checker") {
                64
            } else {
                256
            } {
                black_box(f(k));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "{_name} arm {at} allocations {} bytes {} per four calls",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
