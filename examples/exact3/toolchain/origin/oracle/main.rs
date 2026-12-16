use exact_toolchain::{Refusal, Result};
use serde_json::json;
mod trust_publish_origin {
    pub use exact_toolchain::trust_publish::OriginFloorState;
}
use trust_publish_origin::OriginFloorState;
mod driver;
mod guard_driver;
mod guards;
mod finish;
use exact_toolchain::trust_publish;
use trust_publish::OriginCheckpoint;
mod generated;
mod scan;
mod stage;
#[allow(dead_code, unused_imports)]
mod xtc;
struct Floor {
    timestamp_floor: Option<(u64, Option<[u8; 32]>)>,
    time_floor: u64,
}
struct Signer {
    timestamp_seq_floor: u64,
    time_floor: u64,
}
include!("reference.rs");
include!("reference_clock.rs");

fn err(result: Result<()>) -> Option<(&'static str, String, Option<String>)> {
    result.err().map(|e| (e.code, e.reason, e.remedy))
}
fn merge(ts: bool, prior: driver::Timestamp, seq: u64, hash: Option<[u8; 32]>, emit: bool) -> bool {
    let mut expected = prior;
    let result = if ts {
        merge_timestamp_floor(&mut expected, seq, hash)
    } else {
        let mut m = prior.map(|(s, h)| (s, h.unwrap()));
        let r = merge_targets_floor(&mut m, seq, hash.unwrap());
        expected = m.map(|(s, h)| (s, Some(h)));
        r
    };
    let mut got = prior;
    let reference = err(result);
    let actual = if ts {
        err(driver::merge(&mut got, true, seq, hash))
    } else {
        let mut m = prior.map(|(s, h)| (s, h.unwrap()));
        let r = driver::targets(&mut m, seq, hash.unwrap());
        got = m.map(|(s, h)| (s, Some(h)));
        err(r)
    };
    assert_eq!((&got, &actual), (&expected, &reference));
    if emit {
        println!(
            "{}",
            json!(["merge", ts, prior, seq, hash, expected, reference])
        );
    }
    actual.is_none()
}
fn clock(head: u64, now: u64, prior: Option<u64>, floor: u64, live: bool, emit: bool) -> bool {
    let sf = Signer {
        timestamp_seq_floor: prior.unwrap_or_default(),
        time_floor: floor,
    };
    let f = Floor {
        timestamp_floor: prior.map(|n| (n, None)),
        time_floor: floor,
    };
    let result = reference_clock(f, head, now, !live, sf);
    let expected = result.as_ref().ok().map(|r| {
        [
            r.next_timestamp_seq,
            r.prior_timestamp_seq_floor,
            r.effective_now,
        ]
    });
    let got = driver::clock(head, now, prior, floor, live);
    assert_eq!(got.as_ref().ok(), result.as_ref().ok());
    let error = err(result.map(drop));
    assert_eq!(err(got.map(drop)), error);
    if emit {
        println!(
            "{}",
            json!(["clock", head, now, prior, floor, live, expected, error])
        );
    }
    error.is_none()
}
fn marker(kind: u32, version: u64, emit: bool) {
    let expected = [active_marker_name, prev_targets_name, ts_targets_name][kind as usize](version);
    assert_eq!(driver::marker(kind, version), expected);
    if emit {
        println!("{}", json!(["marker", kind, version, expected]));
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("limits") {
        return scan::limits();
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated::run();
    }
    guards::fixed();
    finish::fixed();
    scan::fixed();
    for version in [
        0,
        1,
        2,
        9,
        10,
        99,
        100,
        255,
        256,
        4096,
        1 << 32,
        1 << 63,
        u64::MAX - 1,
        u64::MAX,
    ] {
        for kind in 0..3 {
            marker(kind, version, true);
        }
    }
    for flags in 0..8 {
        for fail in 0..8 {
            stage::compare(flags, fail, true);
        }
    }
    let mut last = [0; 32];
    last[31] = 1;
    let mut first = [0; 32];
    first[0] = 1;
    for ts in [false, true] {
        for n in [0u64, 1, 9, 10, 1 << 63, u64::MAX] {
            for prior in [None, Some((n, None)), Some((n, Some([0; 32])))] {
                if !ts && matches!(prior, Some((_, None))) {
                    continue;
                }
                for s in
                    std::collections::BTreeSet::from([n.saturating_sub(1), n, n.saturating_add(1)])
                {
                    for hash in [None, Some([0; 32]), Some(last), Some(first)] {
                        if ts || hash.is_some() {
                            merge(ts, prior, s, hash, true);
                        }
                    }
                }
            }
        }
    }
    for live in [true, false] {
        for prior in [
            None,
            Some(0),
            Some(1),
            Some(9),
            Some(u64::MAX - 1),
            Some(u64::MAX),
        ] {
            for head in [0, 1, 9, 10, 11, u64::MAX] {
                for (now, time) in [(0, 0), (0, 1), (2, 1), (u64::MAX, u64::MAX)] {
                    clock(head, now, prior, time, live, true);
                }
            }
        }
    }
}
