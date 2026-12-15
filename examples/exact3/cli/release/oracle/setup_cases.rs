#![allow(dead_code, unused_imports)]
use exact_op::{Outcome, Request};
use exact_toolchain_api::{plan_host_target, HostEnvironment, ReleasePlatform, Target};
use serde_json::json;
use std::hint::black_box;
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
mod controller {
    use exact_diag::{ids, Applicability, Diagnostic, Fix};
    use exact_op::{Outcome, Request};
    use exact_toolchain_api::TARGET;
    use std::path::{Path, PathBuf};
    include!("setup.rs");
    pub fn run(tag: &str, check: bool, bits: usize) -> Outcome {
        render_setup(
            tag,
            check,
            &std::array::from_fn::<_, 4, _>(|i| ((bits >> i) & 1) as u32),
        )
    }
    pub fn trace(mac: bool, bits: usize) -> Vec<(u32, u32, String, bool)> {
        let mut rows = vec![];
        let actual = probe(mac, |op, root, path| {
            let found = bits & (1 << op) != 0;
            rows.push((op, root, path.to_owned(), found));
            found
        });
        let xcode = mac && (bits & 0x60 != 0);
        assert_eq!(
            actual,
            [
                (mac && bits & 2 != 0) as u32,
                xcode as u32,
                ((bits >> 7) & 1) as u32,
                ((bits >> 2) & 1) as u32
            ]
        );
        rows
    }
}
include!("original_setup.rs");
fn same(a: Outcome, b: Outcome) {
    assert_eq!(
        (a.result, a.text, a.findings, a.next, a.artifacts),
        (b.result, b.text, b.findings, b.next, b.artifacts)
    );
}
fn main() {
    let tags = Target::ALL
        .map(|t| t.tag())
        .into_iter()
        .chain([
            "",
            "unknown",
            "aarch64-apple-ios",
            "x86_64-pc-windows-msvc\0",
        ])
        .collect::<Vec<_>>();
    if let Some(task) = std::env::args().nth(1) {
        let typed = std::env::args().nth(2).unwrap() == "adapter";
        let mut count = 0;
        let start = std::time::Instant::now();
        for _ in 0..32 {
            for tag in &tags {
                if task == "signing" {
                    if typed {
                        black_box(controller::signing_unavailable(black_box(tag)));
                    } else {
                        black_box(exact_cli::build_signing_unavailable(black_box(tag)));
                    }
                    count += 1;
                } else {
                    for bits in 0..16 {
                        if typed {
                            black_box(controller::run(black_box(tag), true, bits));
                        } else {
                            black_box(stock(black_box(tag), true, bits));
                        }
                        count += 1;
                    }
                }
            }
        }
        println!("{} {count}", start.elapsed().as_nanos());
        return;
    }
    for tag in tags {
        let signing = exact_cli::build_signing_unavailable(tag);
        assert_eq!(signing, controller::signing_unavailable(tag));
        println!("{}", json!(["signing", tag, signing]));
        for bits in 0..16 {
            for check in [false, true] {
                let expected = stock(tag, check, bits);
                let row = json!(["setup", tag, check, bits, expected.result, expected.text]);
                same(expected, controller::run(tag, check, bits));
                println!("{row}")
            }
        }
    }
    for mac in [false, true] {
        for bits in 0..128 {
            let bits = bits * 2;
            let trace = controller::trace(mac, bits);
            let mut ops = vec![];
            if mac {
                ops.push(1);
            }
            ops.push(2);
            if mac {
                ops.push(3);
                if bits & 8 == 0 {
                    ops.push(4);
                }
                ops.push(5);
                if bits & 32 == 0 {
                    ops.push(6);
                }
            }
            ops.push(7);
            assert_eq!(trace.iter().map(|t| t.0).collect::<Vec<_>>(), ops);
            let mut base = 0;
            for (op, root, path, _) in &trace {
                if *op == 5 {
                    base = if bits & 8 != 0 {
                        2
                    } else if bits & 16 != 0 {
                        1
                    } else {
                        0
                    };
                }
                assert_eq!(*root, base);
                let suffix = "Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk";
                let expect = match op {
                    1 => "/Applications/Xcode.app".into(),
                    2 => "EXACT_REMOTE_IOS_HOST".into(),
                    3 => "DEVELOPER_DIR".into(),
                    4 => "/var/db/xcode_select_link".into(),
                    5 | 6 => format!(
                        "{}{}{suffix}",
                        ["/Applications/Xcode.app/", "/var/db/xcode_select_link/", ""]
                            [base as usize],
                        if *op == 5 { "" } else { "Contents/Developer/" }
                    ),
                    7 => String::new(),
                    _ => unreachable!(),
                };
                assert_eq!(path, &expect);
            }
            println!("{}", json!(["probe", mac, bits, trace]));
        }
    }
    for check in [false, true] {
        let mut input = vec!["setup".to_owned()];
        if check {
            input.push("--check".into());
        }
        let (op, r) = exact_cli::parse::parse(
            &exact_cli::grammar(),
            &input,
            &std::env::current_dir().unwrap(),
        )
        .unwrap();
        same((op.handler)(&r), controller::setup(&r));
    }
}
