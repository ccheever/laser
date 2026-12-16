// Feed the original source and the actual adapter the same session responses.
// The mock on both sides uses the six relevant Verdict ordinals.
mod ce_bindings {
    include!("abi/data.rs");
}
impl Verdict {
    const ALL: [Verdict; 17] = {
        let mut a = [Verdict::Accepted; 17];
        a[4] = Verdict::Dropped;
        a[8] = Verdict::OwnerGone;
        a[14] = Verdict::Cancelled;
        a[15] = Verdict::CommitRefused;
        a[16] = Verdict::AppRefused;
        a
    };
}
mod adapted {
    use super::*;
    // ENGINE
    mod adapter {
        include!("adapter.rs");
    }
}
thread_local! { static PEAK: std::cell::Cell<usize> = const {std::cell::Cell::new(0)}; }

fn entries_of(pages: &[[u64; 67]]) -> BTreeMap<usize, (u64, u64)> {
    let mut seen = BTreeMap::new();
    for page in pages {
        for (i, pair) in page[3..].chunks_exact(2).enumerate() {
            if pair[1] != 0 {
                let key = ((page[0] << 5) as usize) | i;
                assert!(seen.insert(key, (pair[0], pair[1])).is_none());
            }
        }
    }
    seen
}

fn scale(keys: impl IntoIterator<Item = usize>) -> String {
    use std::time::Instant;
    let ids: Vec<_> = keys.into_iter().collect();
    let mut stock = engine::<true>();
    let mut port = adapted::engine::<true>();
    PEAK.with(|m| m.set(0));
    let start = Instant::now();
    for &i in &ids {
        stock.session = Some(Session(Some(i)));
        let cap = Capability {
            record: Work(i as u64),
        };
        assert_eq!(
            stock.publish_module_value(&cap, 1, Value(true)),
            Verdict::Accepted
        );
    }
    let rust_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    for &i in &ids {
        port.session = Some(Session(Some(i)));
        let cap = Capability {
            record: Work(i as u64),
        };
        assert_eq!(
            port.publish_module_value(&cap, 1, Value(true)),
            Verdict::Accepted
        );
    }
    let k_ns = start.elapsed().as_nanos();
    assert_eq!(port.view.status.0, stock.view.status.0);
    assert_eq!(entries_of(&port.module_samples), stock.module_samples);
    let peak = PEAK.with(|m| m.get());
    // Query every existing page again, including the deepest possible leaf.
    for &i in ids.iter().rev() {
        stock.session = Some(Session(Some(i)));
        port.session = Some(Session(Some(i)));
        let cap = Capability {
            record: Work(i as u64),
        };
        for ok in [false, true] {
            assert_eq!(
                port.publish_module_value(&cap, 2, Value(ok)),
                stock.publish_module_value(&cap, 2, Value(ok))
            );
        }
    }
    assert_eq!(port.view.status.0, stock.view.status.0);
    assert_eq!(entries_of(&port.module_samples), stock.module_samples);
    let max_calls = PEAK.with(|m| m.get());
    format!(
        r#"{{"resources":{},"pages":{},"rust_ns":{rust_ns},"k_ns":{k_ns},"first_peak":{peak},"max_calls":{max_calls}}}"#,
        ids.len(),
        port.module_samples.len()
    )
}

// Alternate sequential and widely separated ids. Match each verdict and
// status update, with full-state checks every 4096 calls and at the end.
fn mixed() -> usize {
    let mut stock = engine::<true>();
    let mut port = adapted::engine::<true>();
    let mut seed = 17u64;
    let count = 1_000_000;
    for step in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id = (seed >> 48) as usize % 512;
        let i = if id < 256 {
            id
        } else {
            id.wrapping_mul(0x9e3779b97f4a7c15)
        };
        let (old, prev) = stock.module_samples.get(&i).copied().unwrap_or_default();
        let ticket = if seed & 8 == 0 { seed } else { old };
        let sequence = match (seed >> 10) & 7 {
            0 => 0,
            1 => u64::MAX,
            2 => prev + 2,
            _ if ticket == old => prev + 1,
            _ => 1,
        };
        let cap = Capability {
            record: Work(ticket),
        };
        let ok = seed & 16 != 0;
        stock.session = Some(Session(Some(i)));
        port.session = Some(Session(Some(i)));
        assert_eq!(
            port.publish_module_value(&cap, sequence, Value(ok)),
            stock.publish_module_value(&cap, sequence, Value(ok))
        );
        assert_eq!(port.view.status.0, stock.view.status.0);
        if step % 4096 == 0 {
            assert_eq!(entries_of(&port.module_samples), stock.module_samples);
        }
    }
    assert_eq!(entries_of(&port.module_samples), stock.module_samples);
    count
}

fn main() {
    let mixed = mixed();
    let mut stock = engine::<true>();
    let mut port = adapted::engine::<true>();
    let mut steps = 0;
    let mut bytes = 0;
    let mut entries = 0;
    let mut publish = |i: usize, ticket: u64, sequence: u64, ok: bool| {
        stock.session = Some(Session(Some(i)));
        port.session = Some(Session(Some(i)));
        let cap = Capability {
            record: Work(ticket),
        };
        let want = stock.publish_module_value(&cap, sequence, Value(ok));
        let got = port.publish_module_value(&cap, sequence, Value(ok));
        assert_eq!(got, want, "{i} {ticket} {sequence} {ok}");
        assert_eq!(port.view.status.0, stock.view.status.0);
        let seen = entries_of(&port.module_samples);
        assert_eq!(
            port.module_samples.len(),
            seen.keys()
                .map(|k| k >> 5)
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        );
        assert_eq!(seen, stock.module_samples);
        steps += 1;
        if i == 3_000_000 && sequence == 1 {
            bytes = std::mem::size_of_val(port.module_samples.as_slice());
            entries = seen.len();
        }
    };
    for i in 0..10 {
        publish(i, i as u64, 1, true);
    }
    publish(3_000_000, 0, 1, true);
    for i in [1 << 32, usize::MAX, usize::MAX - 1, 1 << 31] {
        publish(i, 0, 1, false);
        publish(i, 0, 1, true);
        publish(i, 0, 2, true);
        publish(i, u64::MAX, 1, true);
    }
    for i in 10..145 {
        publish(i, 0, 1, true);
    }
    for i in (0..145).rev() {
        publish(i, 0, 2, true);
    }
    publish(3_000_000, 0, 2, true);
    assert_eq!(entries, 11);
    assert_eq!(bytes, 1072);
    let growth = [1000, 4000, 16000].map(|n| scale(0..n)).join(",");
    let deepest = scale((5..64).map(|i| 1usize << i).chain([0]));
    assert_eq!(PEAK.with(|m| m.get()), 61);
    println!(
        r#"{{"inputs":{steps},"mixed":{mixed},"entries":{entries},"page_bytes":{bytes},"pages":{},"growth":[{growth}],"deepest":{deepest}}}"#,
        port.module_samples.len()
    );
}
