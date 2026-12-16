// Standalone comparison example. The regular test and timing binaries
// never contain these counters, alternate returns or panic catches.
#![allow(dead_code, unused_imports)]
use exact_engine_api::Platform;
use exact_engine_cost as stock;
use exact_scene::text::{
    AxisOffer, Measurement, Paragraph, ResolvedStyle, StyledPlatform, TextRun,
};
use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
use std::process::Command;
mod generated;
mod port;
mod press;

thread_local! {
    static SKIP: Cell<&'static str> = const { Cell::new("") };
    static WATCH: Cell<&'static str> = const { Cell::new("") };
    static ALSO: Cell<&'static str> = const { Cell::new("") };
    static SECOND: Cell<bool> = const { Cell::new(false) };
    static HIT: Cell<bool> = const { Cell::new(false) };
}

fn returned(symbol: &str) {
    if ALSO.get() == symbol {
        SECOND.set(true);
    }
    if WATCH.get() == symbol {
        if !cfg!(target_os = "macos") && symbol == "ec_bracket" {
            eprintln!("observed {symbol}");
        }
        HIT.set(true);
    }
}
fn skip(name: &str) -> bool {
    SKIP.get() == name
}
fn challenge<T>(name: &'static str, symbol: &'static str, mut entry: impl FnMut() -> T) -> T {
    let second = match name {
        "run_with" => "ec_run",
        "rows_run" => "ec_rows_run",
        "positioned" => "ec_witness",
        _ => "",
    };
    ALSO.set(second);
    SECOND.set(false);
    WATCH.set(symbol);
    HIT.set(false);
    SKIP.set(name);
    drop(entry());
    assert!(
        !HIT.get() && !SECOND.get(),
        "bypass still reached {symbol} for {name}"
    );
    SKIP.set("");
    let result = entry();
    assert!(HIT.get(), "{name} returned without {symbol}");
    assert!(
        second.is_empty() || SECOND.get(),
        "{name} returned without {second}"
    );
    WATCH.set("");
    ALSO.set("");
    println!("refused {name} bypass, witnessed {symbol} {second}");
    result
}
fn styled<'a>(runs: &'a [TextRun<'a>], width: AxisOffer) -> Measurement<'a> {
    Measurement {
        runs,
        paragraph: Paragraph::initial(ResolvedStyle::initial()),
        width,
        height: AxisOffer::MaxContent,
        exclusions: &[],
        atoms: Default::default(),
    }
}
// The pin aborts on panic. A failed process must name the expected
// cause, not merely return a nonzero code.
fn negative(case: &str) {
    match case {
        "median_rust" => {
            stock::median(vec![]);
        }
        "median_k" => {
            port::median(vec![]);
        }
        "short_rust" => {
            stock::summary(&[
                stock::Sample {
                    phases: vec![("a".into(), stock::Cost::default())],
                    ..Default::default()
                },
                stock::Sample::default(),
            ]);
        }
        "short_k" => {
            port::summary(&[
                port::Sample {
                    phases: vec![("a".into(), port::Cost::default())],
                    ..Default::default()
                },
                port::Sample::default(),
            ]);
        }
        "marked" | "measured" => {
            WATCH.set("ec_bracket");
            if std::env::args().nth(2).is_some() {
                SKIP.set(if case == "marked" {
                    "marked"
                } else {
                    "measured"
                });
            }
            if case == "marked" {
                port::counter::marked(|| 1);
            } else {
                port::measured(|| 1);
            }
        }
        _ => unreachable!(),
    }
}

fn main() {
    if let Some(case) = std::env::args().nth(1) {
        return negative(&case);
    }
    challenge("plain", "ec_plain", || {
        Platform::measure(&port::Font, "a", 10., 5.)
    });
    let runs = [TextRun::new("a", ResolvedStyle::initial())];
    let r = styled(&runs, AxisOffer::MinContent);
    challenge("styled", "ec_styled", || {
        StyledPlatform::measure(&port::Font, &r)
    });
    assert_eq!(
        challenge("ceiling", "ec_ceiling", || port::ceiling(2, 1)),
        stock::ceiling(2, 1)
    );
    assert_eq!(
        challenge("calibration", "ec_calibration", || port::calibration(
            0, 10000, 10201
        )),
        stock::calibration(0, 10000, 10201)
    );
    assert_eq!(
        challenge("law", "ec_law", || port::law(1., 2., None)),
        stock::law(1., 2., None)
    );
    assert_eq!(
        challenge("median", "ec_median", || port::median(vec![2, 1])),
        stock::median(vec![2, 1])
    );
    let a = port::Sample::default();
    challenge("same", "ec_same", || port::same(&a, &a)).unwrap();
    challenge("cost", "ec_cost", || a.cost());
    challenge("summary", "ec_values_report", || {
        port::summary(std::slice::from_ref(&a))
    });
    let plan = challenge("rows_plan", "ec_rows_plan", port::rows_plan);
    assert_eq!(plan, stock::rows_plan());
    let pool = &port::resident::RESIDENT;
    unsafe {
        let l = Layout::from_size_align(20, 8).unwrap();
        let p = challenge("alloc", "ec_resident", || pool.alloc(l));
        assert!(!p.is_null());
        p.write(42);
        let q = challenge("realloc", "ec_move", || pool.realloc(p, l, 65536));
        assert!(!q.is_null());
        assert_eq!(q.read(), 42);
        let big = Layout::from_size_align(65536, 8).unwrap();
        challenge("dealloc", "ec_resident", || pool.dealloc(q, big));
    }
    assert_eq!(challenge("asked", "ec_asked", port::resident::asked), 65536);
    assert_eq!(
        challenge("waiting", "ec_waiting", || port::resident::waiting(65536)),
        1
    );

    let exe = std::env::current_exe().unwrap();
    for (case, reason) in [
        ("median_rust", "index out of bounds"),
        ("median_k", "ContractViolation"),
        ("short_rust", "index out of bounds"),
        ("short_k", "assertion failed"),
    ] {
        let child = Command::new(&exe).arg(case).output().unwrap();
        let msg = String::from_utf8_lossy(&child.stderr);
        assert!(
            !child.status.success() && msg.contains(reason),
            "{case}: {msg}"
        );
        println!("panic {case} {reason}");
    }
    if cfg!(target_os = "macos") {
        challenge("marked", "ec_bracket", || port::counter::marked(|| 1));
        challenge("measured", "ec_bracket", || port::measured(|| 1));
    } else {
        for case in ["marked", "measured"] {
            let child = Command::new(&exe).arg(case).output().unwrap();
            let msg = String::from_utf8_lossy(&child.stderr);
            assert!(
                !child.status.success()
                    && msg.contains("observed ec_bracket")
                    && msg.contains("instruction measurements need macOS"),
                "{case}: {msg}"
            );
            let skipped = Command::new(&exe).args([case, "skip"]).output().unwrap();
            assert!(skipped.status.success() && skipped.stderr.is_empty());
            println!("refused {case} bypass on unsupported host");
        }
    }
    if cfg!(target_os = "macos") {
        let notes = contract::compile_path(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/notes/app.contract"),
        )
        .unwrap()
        .encode();
        challenge("run", "ec_run", || {
            port::run(port::core_engine(&notes), 10, 1)
        });
        challenge("run_with", "ec_drain", || {
            port::run_with(port::core_engine(&notes), 10, 1, true)
        });
        challenge("rows_run", "ec_witness", || {
            port::rows_run(port::core_engine(&plan), 10, 1)
        });
        challenge(
            "positioned",
            "ec_press_report",
            port::rows::positioned_press_laws,
        );
    } else {
        for name in ["run", "run_with", "rows_run", "positioned"] {
            println!("not_run {name} requires macOS process counters");
        }
    }
    generated::compare();
}
