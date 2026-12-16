// Borrow release.rs verbatim and substitute only the fetch, unpack and
// publication effects. The real workspace retains the pinned unpacker.
use super::{driver, json, refuse, view, Manifest, Refusal, Result, Use};
use exact_toolchain::{Component, Part};
use std::{cell::RefCell, collections::BTreeMap};
type Files = usize;
include!("archive_reference.rs");
const NAMES: [&str; 12] = [
    "core",
    "android-host",
    "browser",
    "debug-symbols",
    "game-engine",
    "ios-dev-host",
    "ios-host",
    "ios-sim-host",
    "javascript",
    "managed-rust",
    "web-bake",
    "web-motion",
];
#[derive(Default)]
struct Script {
    count: usize,
    at: usize,
    fault: u8,
    trace: Vec<usize>,
}
thread_local! { static SCRIPT:RefCell<Script>=RefCell::default(); }
fn event(op: usize, i: usize) -> (usize, u8) {
    SCRIPT.with(|s| {
        let mut state = s.borrow_mut();
        state.trace.push(op * 16 + i);
        (state.count, if state.at == i { state.fault } else { 0 })
    })
}
fn fail() -> Refusal {
    Refusal::with_remedy("code", "failed", "retry")
}
fn hash(i: usize) -> String {
    format!("{i:064x}")
}
fn size(i: usize) -> u64 {
    100 + i as u64
}
fn fetch(h: &str, n: u64) -> Result<Vec<u8>> {
    let i = usize::from_str_radix(h, 16).unwrap();
    assert_eq!(n, size(i));
    if event(2, i).1 == 1 {
        Err(fail())
    } else {
        Ok(vec![i as u8])
    }
}
fn unpack(b: &[u8], h: &str, t: &str) -> Result<(Manifest, Files)> {
    let i = b[0] as usize;
    assert_eq!(h, hash(i));
    assert_eq!(t, "target");
    let (count, fault) = event(3, i);
    if fault == 2 {
        return Err(fail());
    }
    let mut parts = BTreeMap::new();
    if i == 0 || fault == 10 {
        for j in 1..=count {
            if j == count && fault == 5 {
                continue;
            }
            let name = if j == count && fault == 8 {
                "other"
            } else {
                NAMES[j]
            };
            parts.insert(
                name.to_owned(),
                Part {
                    sha256: if j == count && fault == 7 {
                        hash(15)
                    } else {
                        hash(j)
                    },
                    archive_bytes: size(j) + u64::from(j == count && fault == 6),
                },
            );
        }
    }
    let component =
        Component::from_part_name(NAMES[if fault == 4 { (i + 1) % 12 } else { i }]).unwrap();
    Ok((
        Manifest {
            version: 1,
            commit: if fault == 3 { "bad" } else { "rev" }.into(),
            component,
            target: t.into(),
            parts,
            files: BTreeMap::new(),
        },
        i,
    ))
}
fn accept(a: VerifiedArchive) -> Result<()> {
    let i = a.files;
    assert_eq!(a.bytes, vec![i as u8]);
    assert_eq!(a.hash, hash(i));
    if event(6, i).1 == 9 {
        Err(fail())
    } else {
        Ok(())
    }
}
fn one(usage: Option<Use>, count: usize, at: usize, fault: u8) {
    let arch = |i| Archive {
        hash: hash(i),
        archive_bytes: size(i),
    };
    let record = CommitRecord {
        commit: "rev".into(),
        target: "target".into(),
        tree: None,
        version: None,
        core: arch(0),
        parts: (1..=count)
            .map(|i| (NAMES[i].to_owned(), arch(i)))
            .collect(),
    };
    SCRIPT.with(|s| {
        *s.borrow_mut() = Script {
            count,
            at,
            fault,
            trace: vec![],
        }
    });
    let a = view(match usage {
        None => record.verify_archives(fetch, accept),
        Some(_) => record.verify_selected_archives(usage, fetch, accept),
    });
    let expected = SCRIPT.with(|s| std::mem::take(&mut s.borrow_mut().trace));
    let rows = record
        .archives()
        .map(|(n, a)| (n, a.hash.as_str(), a.archive_bytes))
        .collect::<Vec<_>>();
    let b = view(driver::archives(
        &record.commit,
        usage,
        rows.len() - 1,
        |rank| rows[rank],
        fetch,
        |v, h| unpack(v, h, &record.target),
        |hash, bytes, files| accept(VerifiedArchive { hash, bytes, files }),
    ));
    assert_eq!(a, b, "usage {usage:?} at {at} fault {fault}");
    SCRIPT.with(|s| assert_eq!(s.borrow().trace, expected));
    let tag = match &a {
        Ok(()) => 0,
        Err(("code", _, None)) => 1,
        Err(("toolchain.manifest-mismatch", _, None)) => 2,
        Err(("code", _, Some(_))) => 3,
        _ => unreachable!(),
    };
    let text = a.as_ref().err().map(|e| e.1.as_str()).unwrap_or("");
    println!(
        "{}",
        json!([
            "archives",
            usage.map_or(7, |v| v as u32),
            count,
            at,
            fault,
            expected,
            tag,
            text
        ])
    );
}
pub fn cases() {
    for u in [
        None,
        Some(Use::Hostless),
        Some(Use::WebBuild),
        Some(Use::WebMotion),
        Some(Use::WebBake),
        Some(Use::Browser),
        Some(Use::IosDeviceStamp),
        Some(Use::IosSimStamp),
    ] {
        one(u, 11, 0, 0);
    }
    one(None, 0, 0, 0);
    for fault in 1..=9 {
        one(None, 11, 0, fault);
    }
    for fault in [1, 2, 3, 4, 9, 10] {
        one(Some(Use::Browser), 11, 2, fault);
    }
    one(Some(Use::Hostless), 11, 0, 6);
}
