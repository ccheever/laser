use super::{error, refusal, Result};
use std::path::Path;
#[path = "stage_host.rs"]
mod host;
mod stock {
    include!("stock_stage.rs");
}
mod port {
    include!("port_stage.rs");
}
fn io(reason: impl ToString) -> exact_toolchain::Refusal {
    refusal("toolchain.io", reason)
}
macro_rules! scenario {
    ($m:ident,$action:expr,$data:expr) => {{
        let root = host::File(1);
        let dest = host::File(2);
        let path = Path::new("head.json");
        let run = || -> Result<(u32, u64)> {
            if $action == 5 {
                return Ok(match $m::look(&root, path)? {
                    $m::Held::Nothing => (4, 0),
                    $m::Held::File(n) => (5, n),
                    $m::Held::Other => (6, 0),
                });
            }
            if $action == 6 {
                let dir = $m::create_commits(&root)?;
                assert_eq!(dir.0, 2);
                return Ok((0, 0));
            }
            let stage = $m::Staged::new(&root, $data)?;
            match $action {
                2 => stage.install(&dest, path)?,
                3 => stage.replace(path)?,
                4 => drop(stage),
                _ => unreachable!(),
            }
            Ok((0, 0))
        };
        (run().map_err(error), host::snapshot())
    }};
}
pub fn one(action: u32, cut: u32, size: usize, emit: bool) -> bool {
    let data: Vec<_> = (0..size).map(|i| i as u8).collect();
    host::reset(cut);
    let (want, trace) = scenario!(stock, action, &data);
    host::reset(cut);
    let (actual, seen) = scenario!(port, action, &data);
    assert_eq!(seen, trace, "operation {action}, cut {cut}, size {size}");
    assert_eq!(actual, want, "operation {action}, cut {cut}, size {size}");
    if emit {
        let tag = match &want {
            Ok((n, _)) => *n,
            Err(("toolchain.head-invalid", _, _)) => 2,
            Err((_, s, _)) if s == "cannot name publication stage" => 3,
            Err((_, s, _)) if s == "failed to write whole buffer" => 7,
            Err(_) => 1,
        };
        println!(
            "{}",
            serde_json::json!([
                "stage",
                action,
                size,
                cut,
                trace.calls,
                trace.bytes.len(),
                trace.published,
                tag,
                want.err()
            ])
        );
    }
    actual.is_ok()
}
pub fn vectors() {
    for action in 2..=4 {
        for size in [0, 1, 9] {
            for cut in 0..=14 {
                one(action, cut, size, true);
            }
        }
    }
    for cut in 0..=5 {
        one(5, cut, 0, true);
    }
    for cut in 0..=4 {
        one(6, cut, 0, true);
    }
}

mod fault {
    include!("fault_stage.rs");
}
// The ordinary control must agree with stock. The six edited call sites
// must fail a real operation, stage name or directory name assertion.
pub fn control() {
    let label = std::env::var("XTC_STAGE_CONTROL").unwrap();
    let action = match label.split('-').last().unwrap() {
        "step" => 5,
        "name" => 4,
        "text" => 6,
        _ => unreachable!(),
    };
    host::reset(0);
    let want = scenario!(stock, action, b"abc");
    host::reset(0);
    let seen = scenario!(fault, action, b"abc");
    assert_eq!(want, seen);
}
