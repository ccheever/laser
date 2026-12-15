// Functional replay only. Never interpret a non-macOS instruction count as a measurement.
use exact_core_cost::{
    calibrate::{notes_layout, rows_layout, start_layout_capture, stop_layout_capture},
    drive::{notes_reply, rows_op_with, window_exchange_op, Op, Options},
    judge::*,
    *,
};
use exact_engine_cost::Sample;
use std::path::{Path, PathBuf};

/* HELPERS */

fn report(n: usize, label: &str, s: Sample) {
    let phases: Vec<_> = s.phases.iter().map(|(name, _)| name).collect();
    println!(
        "CELL {n} {label} {:?} {:?} {} {} {} {} {} {} {} {} {} {:?} {:?} {:?} {:?}",
        phases,
        s.publications,
        s.blocked,
        s.frames.len(),
        s.body_bytes,
        s.bytes,
        s.changed,
        s.revisions,
        s.reads,
        s.writes,
        s.texts.len(),
        s.read_names,
        s.write_names,
        s.url,
        s.texts
    );
}

fn capture(calls: &mut usize) {
    if *calls == 0 {
        start_layout_capture();
    } else {
        stop_layout_capture();
    }
    *calls += 1;
}

fn main() {
    // The pinned release profile aborts on panic. Preserve the refusal
    // for each turn on a host without the counter in a child process.
    if std::env::args().nth(1).as_deref() == Some("--notes") {
        let n = std::env::args().nth(2).unwrap().parse().unwrap();
        let turn = std::env::args().nth(3).unwrap().parse().unwrap();
        let notes = decode(product::notes::BYTES);
        exact_engine_cost::run_with(product::notes::core(&notes), n, turn, true);
        return;
    }
    for (name, bytes) in [
        ("hello_core", product::hello::BYTES),
        ("rows_core", product::rows::BYTES),
        ("notes_core", product::notes::BYTES),
    ] {
        let plan = plan_of(name).encode();
        assert_eq!(plan, bytes);
        std::fs::write(format!("{name}.bin"), plan).unwrap();
        println!("PLAN {name} {}", bytes.len());
    }
    let rows = decode(product::rows::BYTES);
    let scroll = decode(product::scroll::BYTES);
    let parent = decode(product::parent::BYTES);
    let (list, window) = (decode(product::list::BYTES), decode(product::window::BYTES));
    let notes = decode(product::notes::BYTES);
    for n in SIZES {
        report(
            n,
            "control",
            rows_op_with(
                core(&rows).unwrap(),
                n,
                Op::Press(0),
                none,
                &Options::default(),
            ),
        );
        for (subject, op, _) in rows_laws(n) {
            let sample = match subject {
                /* SUBJECTS */
            };
            report(n, &rows_name(subject, op, n), sample);
        }
        for (turn, name, _) in NOTES {
            if cfg!(target_os = "macos") {
                let sample =
                    exact_engine_cost::run_with(product::notes::core(&notes), n, turn, true);
                report(n, name, sample);
            } else {
                let child = std::process::Command::new(std::env::current_exe().unwrap())
                    .arg("--notes")
                    .arg(n.to_string())
                    .arg(turn.to_string())
                    .output()
                    .unwrap();
                let stderr = String::from_utf8_lossy(&child.stderr);
                assert!(!child.status.success(), "unexpected hardware reading");
                let why = stderr
                    .lines()
                    .find(|line| {
                        line.starts_with("instruction measurements need macOS ri_instructions")
                    })
                    .unwrap_or_else(|| panic!("unexpected failure for {n} {name} {stderr}"));
                println!("REFUSAL {n} {name} {why}");
            }
        }
        if n >= 100 {
            report(
                n,
                "window-exchange",
                window_exchange_op(product::window::core(&window), n, &blocked()),
            );
        }
        let mut calls = 0;
        let e = product::notes::core_with_layout(&notes, notes_layout::<false>);
        report(
            n,
            "notes-layout",
            notes_reply(e, n, |_| capture(&mut calls)),
        );
        assert!(calls >= 2);
    }
    for dirty in [false, true] {
        for n in if dirty { [10, 100, 1000, 1000] } else { SIZES } {
            let layout = if dirty {
                rows_layout::<true>
            } else {
                rows_layout::<false>
            };
            let e = product::rows::core_with_layout(&rows, layout);
            let mut calls = 0;
            let sample = rows_op_with(
                e,
                n,
                Op::One(n / 2),
                |_| capture(&mut calls),
                &Options {
                    frames: false,
                    ..Options::default()
                },
            );
            assert!(calls >= 2);
            report(
                n,
                if dirty { "dirty-layout" } else { "rows-layout" },
                sample,
            );
        }
    }
}
