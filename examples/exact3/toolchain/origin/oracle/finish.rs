use super::*;
use std::cell::RefCell;
struct File(u8);
struct AtFlags;
impl AtFlags {
    fn empty() -> Self {
        Self
    }
}
struct PreparedOriginTrust {
    trust_fd: Option<File>,
    root_version: u64,
    root_stage: Option<String>,
    targets_stage: Option<String>,
    timestamp_stage: Option<String>,
}
const TRUST_SUBDIR: &str = "trust";
include!("reference_finish.rs");
include!("finish_driver.rs");
thread_local! { static REQUESTS:RefCell<(u32,Vec<u8>)>=const{RefCell::new((0,Vec::new()))}; }
fn received(op: u8) -> std::io::Result<()> {
    REQUESTS.with(|log| {
        let mut state = log.borrow_mut();
        state.1.push(op);
        if u32::from(op) == state.0 {
            Err(std::io::Error::other(format!("failed at {op}")))
        } else {
            Ok(())
        }
    })
}
fn renameat(from: &File, name: &str, to: &File, dest: &str) -> std::io::Result<()> {
    assert_eq!((from.0, to.0), (1, 1));
    let op = match (name, dest) {
        ("stage-t", "targets") => 1,
        ("stage-s", "timestamp") => 2,
        _ => unreachable!(),
    };
    received(op)
}
fn unlinkat(dir: &File, name: &str, _: AtFlags) -> std::io::Result<()> {
    assert_eq!(dir.0, 1);
    received(match name {
        "stage-r" => 10,
        "stage-t" => 11,
        "stage-s" => 12,
        _ => unreachable!(),
    })
}
fn cleanup_stale_stage_files(dir: &File, _: u64) -> Result<()> {
    assert_eq!(dir.0, 1);
    received(8).map_err(io)
}
fn prepared(flags: u32, version: u64) -> PreparedOriginTrust {
    PreparedOriginTrust {
        trust_fd: (flags & 1 != 0).then_some(File(1)),
        root_version: version,
        root_stage: (flags & 2 != 0).then(|| "stage-r".into()),
        targets_stage: (flags & 4 != 0).then(|| "stage-t".into()),
        timestamp_stage: (flags & 8 != 0).then(|| "stage-s".into()),
    }
}
fn flags(p: &PreparedOriginTrust) -> u32 {
    u32::from(p.trust_fd.is_some())
        | u32::from(p.root_stage.is_some()) << 1
        | u32::from(p.targets_stage.is_some()) << 2
        | u32::from(p.timestamp_stage.is_some()) << 3
}
fn finish(kind: u32, bits: u32, fault: u32, version: u64, exposed: bool, emit: bool) -> bool {
    let run = |k: bool| {
        REQUESTS.with(|log| *log.borrow_mut() = (fault, Vec::new()));
        let mut p = prepared(bits, version);
        let dest = if kind == 0 { "targets" } else { "timestamp" };
        let observed = bits & 16 != 0;
        let mut sync = |fd: &File, name: &str| {
            if fd.0 == 2 {
                assert_eq!(name, TRUST_SUBDIR);
                received(6).map_err(io)
            } else {
                assert_eq!(name, dest);
                received(4).map_err(io)
            }
        };
        let mut watch = |op: InstallOp, name: &str| {
            if !observed {
                return Ok(());
            }
            let event = match op {
                InstallOp::StageRename => 3,
                InstallOp::StageSync => 5,
                InstallOp::OriginDirSync => 7,
                InstallOp::CleanupStale => 9,
                _ => unreachable!(),
            };
            assert_eq!(name, if event <= 5 { dest } else { TRUST_SUBDIR });
            received(event).map_err(io)
        };
        let outcome = if k {
            p.xtc_end(
                kind,
                Some(&File(2)),
                dest,
                exposed,
                &mut sync,
                observed,
                |op, name| watch(xtc_observe(op), name),
            )
        } else {
            match kind {
                0 | 1 => p.rename_stage_and_sync(dest, kind == 1, exposed, &mut sync, &mut watch),
                2 => p.finish_install(&File(2), exposed, &mut sync, &mut watch),
                3 => {
                    p.discard();
                    Ok(())
                }
                _ => unreachable!(),
            }
        };
        let trace = REQUESTS.with(|log| std::mem::take(&mut log.borrow_mut().1));
        (trace, flags(&p), err(outcome))
    };
    let expected = run(false);
    assert_eq!(
        run(true),
        expected,
        "finish {kind} bits {bits} fault {fault}"
    );
    if emit {
        println!(
            "{}",
            json!([
                "finish", kind, bits, fault, version, exposed, expected.0, expected.1, expected.2
            ])
        );
    }
    expected.2.is_none()
}
pub fn preserve(mask: u32, version: u64, exposed: bool, emit: bool) -> bool {
    let names = ["lost-targets", "kept, targets", "", "🦀stamp"];
    let item = |i: usize| (mask & (1u32 << i) != 0).then(|| names[i].to_string());
    let cause = "cause Ω";
    let run = |k| {
        let mut p = prepared(3, version);
        p.targets_stage = item(1);
        p.timestamp_stage = item(3);
        let error = refuse("earlier.error", cause);
        let r = if k {
            p.xtc_preserve(error, item(0), item(2), exposed)
        } else {
            p.preserve_for_forward_recovery(error, item(0), item(2), exposed)
        };
        (flags(&p), r.code, r.reason, r.remedy)
    };
    let expected = run(false);
    assert_eq!(run(true), expected);
    if emit {
        let parts: Vec<_> = (0..4).map(item).collect();
        println!(
            "{}",
            json!(["preserve", version, exposed, cause, parts, expected])
        );
    }
    true
}
pub fn fixed() {
    for mask in 0..16 {
        for exposed in [false, true] {
            for v in [0, u64::MAX] {
                preserve(mask, v, exposed, true);
            }
        }
    }
    for kind in 0..=2 {
        for bits in [1, 5, 9, 15, 17, 21, 25, 31] {
            let faults: &[u32] = match kind {
                0 => &[0, 1, 3, 4, 5],
                1 => &[0, 2, 3, 4, 5],
                _ => &[0, 6, 7, 8, 9],
            };
            for &f in faults {
                finish(kind, bits, f, 17, (bits & 2) != 0, true);
            }
        }
    }
    for bits in 0..16 {
        for fault in [0, 10, 11, 12] {
            finish(3, bits, fault, 0, false, true);
        }
    }
}
pub fn generated(i: usize, n: u64) -> bool {
    let kind = (i % 4) as u32;
    let bits = ((n as u32) & 31) | u32::from(kind != 3);
    finish(kind, bits, (i / 4 % 13) as u32, n, n & 64 != 0, false)
}
