// Link the stock crate as "stock". Its original test module imports this
// facade so the very calls made by those tests supply the replay vectors.
extern crate self as exact_js_admit;
use std::io::Write;
pub use stock::{AdmissionReport, Disposition, GrantedCapabilities, ModuleOrigin};
#[path = "matrix.rs"]
mod matrix;

fn word(dst: &mut Vec<u8>, v: usize) {
    dst.extend(u32::try_from(v).unwrap().to_le_bytes());
}

fn record(
    src: &str,
    o: ModuleOrigin,
    g: GrantedCapabilities,
    rewrite: bool,
    r: &AdmissionReport,
    tail: &str,
) {
    let mut answer = Vec::new();
    let lists = [
        &r.findings,
        &r.admitted_traps,
        &r.bridged_e14,
        &r.guarded_probes,
    ];
    let mut rows = Vec::new();
    for list in lists {
        word(&mut answer, list.len());
        assert!(list.windows(2).all(|p| p[0].byte_start <= p[1].byte_start));
        rows.extend(list);
    }
    word(&mut answer, r.passed() as usize);
    word(&mut answer, r.passed_after_trap_rewrite() as usize);
    word(&mut answer, 0);
    rows.sort_by_key(|f| f.byte_start);
    for f in rows {
        let tag = match f.disposition {
            Disposition::AdmittedGuardedProbe => 0,
            Disposition::AdmittedBridgedE14 => 1,
            Disposition::AdmittedLazyTrap => 2,
            Disposition::Refused => 3,
        };
        for x in [
            tag,
            f.line,
            f.byte_start,
            f.byte_end,
            f.in_function as usize + 2 * f.shorthand_key as usize,
            f.symbol.len(),
            f.reason.len(),
        ] {
            word(&mut answer, x);
        }
        answer.extend(f.symbol.as_bytes());
        answer.extend(f.reason.as_bytes());
    }
    let end = u32::try_from(answer.len()).unwrap();
    answer[24..28].copy_from_slice(&end.to_le_bytes());
    answer.extend(tail.as_bytes());
    let mut packet = vec![
        o as u8,
        g.clock as u8 + 2 * g.timers as u8 + 4 * g.crypto_random as u8,
        rewrite as u8,
    ];
    word(&mut packet, src.len());
    word(&mut packet, answer.len());
    packet.extend(src.as_bytes());
    packet.extend(answer);
    std::fs::OpenOptions::new()
        .append(true)
        .open("vectors.bin")
        .unwrap()
        .write_all(&packet)
        .unwrap();
}

pub fn admit_source(s: &str, o: ModuleOrigin, g: GrantedCapabilities) -> AdmissionReport {
    let r = stock::admit_source(s, o, g);
    record(s, o, g, false, &r, "");
    r
}
pub fn admit_and_rewrite_traps(
    s: &str,
    o: ModuleOrigin,
    g: GrantedCapabilities,
) -> Result<(String, AdmissionReport), AdmissionReport> {
    let result = stock::admit_and_rewrite_traps(s, o, g);
    match &result {
        Ok((text, r)) => record(s, o, g, true, r, text),
        Err(r) => record(s, o, g, true, r, ""),
    }
    result
}

#[test]
fn boundaries() {
    // The random-origin pass refused this source before any escaping.
    let _ = admit_and_rewrite_traps(
        r#"function f(){return Math["a\"\\b"]}"#,
        ModuleOrigin::NodeModules,
        GrantedCapabilities::default(),
    );
    extra("boundaries", 0);
}

#[test]
fn random() {
    // Preserve the sequence used when these groups shared a test.
    let skip = std::fs::read("boundaries")
        .unwrap()
        .split(|x| *x == 0xff)
        .count();
    extra("random", skip);
}

#[test]
fn audit() {
    extra("audit", 0);
}

fn extra(file: &str, skip: usize) {
    let cases = std::fs::read(file).unwrap();
    let mut rng = 4179u32;
    for _ in 0..skip {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
    }
    for bytes in cases.split(|x| *x == 0xff) {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let s = std::str::from_utf8(bytes).unwrap();
        let origin = if rng & 1 == 0 {
            ModuleOrigin::AppAuthored
        } else {
            ModuleOrigin::NodeModules
        };
        let g = GrantedCapabilities {
            clock: rng & 2 != 0,
            timers: rng & 4 != 0,
            crypto_random: rng & 8 != 0,
        };
        let _ = admit_and_rewrite_traps(s, origin, g);
    }
}
