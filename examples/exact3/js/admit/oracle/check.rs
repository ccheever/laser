use exact_js_admit::*;
use std::io::{BufWriter, Write};
mod k {
    include!(concat!(env!("TMPDIR"), "/full/admit.rs"));
}

fn u(data: &[u8], at: usize) -> usize {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize
}
fn compare(data: &[u8], r: &AdmissionReport, tail: &str) {
    let lists = [
        &r.guarded_probes,
        &r.bridged_e14,
        &r.admitted_traps,
        &r.findings,
    ];
    for (i, v) in lists.iter().enumerate() {
        assert_eq!(u(data, 12 - i * 4), v.len())
    }
    assert_eq!(u(data, 16), r.passed() as usize);
    assert_eq!(u(data, 20), r.passed_after_trap_rewrite() as usize);
    let end = u(data, 24);
    let mut seen = [0; 4];
    let mut p = 28;
    while p < end {
        let tag = u(data, p);
        let f = &lists[tag][seen[tag]];
        seen[tag] += 1;
        assert_eq!(
            tag,
            match f.disposition {
                Disposition::AdmittedGuardedProbe => 0,
                Disposition::AdmittedBridgedE14 => 1,
                Disposition::AdmittedLazyTrap => 2,
                Disposition::Refused => 3,
            }
        );
        assert_eq!(u(data, p + 4), f.line);
        assert_eq!(u(data, p + 8), f.byte_start);
        assert_eq!(u(data, p + 12), f.byte_end);
        assert_eq!(
            u(data, p + 16),
            f.in_function as usize + 2 * f.shorthand_key as usize
        );
        let mid = p + 28 + u(data, p + 20);
        let next = mid + u(data, p + 24);
        assert_eq!(std::str::from_utf8(&data[p + 28..mid]).unwrap(), f.symbol);
        assert_eq!(std::str::from_utf8(&data[mid..next]).unwrap(), f.reason);
        p = next;
    }
    assert_eq!(p, end);
    assert_eq!(seen, lists.map(|x| x.len()));
    assert_eq!(std::str::from_utf8(&data[end..]).unwrap(), tail);
}

fn main() {
    let cases = std::fs::read("cases").unwrap();
    let mut stream = BufWriter::new(std::fs::File::create("matched").unwrap());
    let mut total = 0;
    let mut retries = 0;
    let fixtures: usize = std::fs::read_to_string("fixture-count")
        .unwrap()
        .parse()
        .unwrap();
    for (idx, bytes) in cases.split(|x| *x == 0xff).enumerate() {
        let s = std::str::from_utf8(bytes).unwrap();
        let n = bytes.len();
        let mut t = vec![0xdeadbeef; n * 18 + 36];
        let mut b = vec![0xfe; n];
        let mut d = vec![0xcd; 1024 + n * 128];
        for o in 0..2 {
            let origin = if o == 0 {
                ModuleOrigin::AppAuthored
            } else {
                ModuleOrigin::NodeModules
            };
            for g in 0..8 {
                let grants = GrantedCapabilities {
                    clock: g & 1 != 0,
                    timers: g & 2 != 0,
                    crypto_random: g & 4 != 0,
                };
                let r = admit_source(s, origin, grants);
                let tail = match admit_and_rewrite_traps(s, origin, grants) {
                    Ok((out, report)) => {
                        assert_eq!(report, r);
                        assert!(r.passed_after_trap_rewrite());
                        out
                    }
                    Err(report) => {
                        assert_eq!(report, r);
                        assert!(!r.passed_after_trap_rewrite());
                        String::new()
                    }
                };
                for rewrite in [false, true] {
                    if std::env::var_os("TRACE_CASE").is_some() {
                        eprintln!("{idx} {o} {g} {rewrite} {s:?}")
                    }
                    let run = if rewrite {
                        k::ja_admit_and_rewrite_traps
                    } else {
                        k::ja_admit_source
                    };
                    let used = run(bytes, o, g, &mut t, &mut b, &mut d).unwrap() as usize;
                    assert!(used >= 28, "{idx} {s:?} {used}");
                    compare(&d[..used], &r, if rewrite { &tail } else { "" });
                    if o == 1 && g == 0 && idx < fixtures {
                        let expected = d[..used].to_vec();
                        assert_eq!(
                            run(bytes, o, g, &mut t, &mut b, &mut d[..used - 1]).unwrap(),
                            4
                        );
                        assert_eq!(
                            run(bytes, o, g, &mut t, &mut b, &mut d[..used]).unwrap() as usize,
                            used
                        );
                        assert_eq!(&d[..used], expected);
                        retries += 1;
                    }
                    stream.write_all(&(used as u32).to_le_bytes()).unwrap();
                    stream.write_all(&d[..used]).unwrap();
                    total += 1;
                }
            }
        }
    }
    println!("matched {total} public calls, plus {retries} short buffers and retries");
}
