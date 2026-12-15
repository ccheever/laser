use super::{decode, driver, json, refuse, view, Result};
use std::{
    cell::Cell,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
include!("settings_reference.rs");

fn key(debug: bool, pin: Option<&str>, dev: Option<&str>) {
    let hits = Cell::new(0);
    let env = || {
        hits.set(hits.get() + 1);
        dev.map(str::to_owned)
    };
    let reference = view(if debug {
        key1(pin, env)
    } else {
        key0(pin, env)
    });
    let probes = hits.replace(0);
    let k = view(driver::trusted_key(debug, pin, env));
    assert_eq!((probes, &reference), (hits.get(), &k));
    let message = reference.as_ref().err().map(|err| {
        assert_eq!(err.0, "toolchain.key-unavailable");
        assert!(err.2.is_none());
        &err.1
    });
    println!(
        "{}",
        json!([
            "pin",
            debug,
            pin,
            dev,
            probes,
            reference.as_ref().ok(),
            message
        ])
    );
}

fn time(negative: bool, secs: u64, nanos: u32) {
    let delta = Duration::new(secs, nanos);
    let t = if negative {
        UNIX_EPOCH - delta
    } else {
        UNIX_EPOCH + delta
    };
    let reference = view(clock(t));
    let k = view(driver::unix_time(negative, delta));
    assert_eq!(reference, k);
    let message = reference.as_ref().err().map(|err| {
        assert_eq!(err.0, "toolchain.clock-invalid");
        assert!(err.2.is_none());
        &err.1
    });
    println!(
        "{}",
        json!([
            "epoch",
            negative,
            secs,
            nanos,
            reference.as_ref().ok(),
            message
        ])
    );
}
pub fn cases() {
    let zero = "00".repeat(32);
    let pat = "ab01".repeat(16);
    let upper = "AB01".repeat(16);
    for debug in [false, true] {
        for pin in [
            None,
            Some(""),
            Some("10"),
            Some(&upper[..]),
            Some(&pat[..]),
            Some(&zero[..]),
        ] {
            for dev in [
                None,
                Some(""),
                Some("bad"),
                Some(&upper[..]),
                Some(&pat[..]),
                Some(&zero[..]),
            ] {
                key(debug, pin, dev);
            }
        }
        for present in [false, true] {
            for (op, kind, n) in [
                ("read", "head", 0usize),
                ("verify", "head", 1),
                ("read", "archive", 536870912),
                ("read", "métadonnées", usize::MAX),
            ] {
                let hits = Cell::new(0);
                let exists = || {
                    hits.set(hits.get() + 1);
                    present
                };
                let a = observation(debug, exists, op, kind, n);
                let probes = hits.replace(0);
                let b = driver::observe(debug, exists, op, kind, n);
                assert_eq!((probes, &a), (hits.get(), &b));
                println!(
                    "{}",
                    json!(["observe", debug, present, op, kind, n, probes, a])
                );
            }
        }
    }
    for neg in [false, true] {
        for sec in [0, 1, 2_147_483_648u64, 4_294_967_296] {
            for frac in [0, 1, 999_999_999] {
                time(neg, sec, frac);
            }
        }
    }
}
