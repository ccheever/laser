use exact_js_admit::*;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    hint::black_box,
    time::Instant,
};

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let (source, calls) = match name.as_str() {
        "shorthand" => (
            "export function snap() { return { window, ok: 1 }; }".to_owned(),
            20_000,
        ),
        "module" => {
            let chunk = "export function snap(x) { const y = Math.floor(x); return { window, y, t: Date.now(), trace: typeof document }; }\n";
            let size = 4 * 1024 * 1024;
            let mut src = chunk.repeat(size / chunk.len());
            src.push_str(&" ".repeat(size - src.len()));
            (src, 1)
        }
        "spaces" => (" ".repeat(238_609_293), 1),
        _ => unreachable!(),
    };
    let run = || {
        admit_and_rewrite_traps(
            black_box(&source),
            ModuleOrigin::NodeModules,
            GrantedCapabilities::default(),
        )
        .unwrap()
    };
    let mut digest = DefaultHasher::new();
    {
        let (text, report) = run();
        match name.as_str() {
            "shorthand" => {
                assert_eq!(report.admitted_traps.len(), 1);
                assert_eq!(text,"export function snap() { return { window: (()=>{throw new ExactForbiddenGlobalError(\"window\");})(), ok: 1 }; }");
            }
            "module" => assert!(report.admitted_traps.len() > 60000 && text.len() > source.len()),
            _ => assert!(report.passed() && text == source),
        }
        text.hash(&mut digest);
        format!("{report:?}").hash(&mut digest);
    }
    let t = Instant::now();
    for _ in 0..calls {
        black_box(run());
    }
    let elapsed = t.elapsed().as_nanos();
    println!("{} {} {} {}", source.len(), calls, digest.finish(), elapsed);
}
