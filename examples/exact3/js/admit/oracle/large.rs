// Run-length vector for F1. Materialize the input only on native, where
// the Rust oracle and the slice ABI can both represent the entire source.
use exact_js_admit::*;
mod k {
    include!(concat!(env!("TMPDIR"), "/full/admit.rs"));
}

fn main() {
    dense();
    let mut ncases = 0;
    for n in [238_609_293, 238_609_292] {
        let mut s = " ".repeat(n);
        let mut cooked = vec![0; n];
        let mut t = vec![0; 18 * 4096 + 36];
        let mut dst = vec![0; 256];
        for suffix in ["", "window"] {
            s.replace_range(n - suffix.len().., suffix);
            let r = admit_source(&s, ModuleOrigin::AppAuthored, Default::default());
            let mut expected = Vec::new();
            for v in [
                r.findings.len(),
                r.admitted_traps.len(),
                r.bridged_e14.len(),
                r.guarded_probes.len(),
                r.passed() as usize,
                r.passed_after_trap_rewrite() as usize,
                0,
            ] {
                expected.extend((v as u32).to_le_bytes());
            }
            for f in &r.findings {
                assert_eq!(f.disposition, Disposition::Refused);
                for x in [
                    3,
                    f.line,
                    f.byte_start,
                    f.byte_end,
                    f.in_function as usize,
                    f.symbol.len(),
                    f.reason.len(),
                ] {
                    expected.extend((x as u32).to_le_bytes());
                }
                assert!(!f.shorthand_key);
                expected.extend(f.symbol.as_bytes());
                expected.extend(f.reason.as_bytes());
            }
            let length = expected.len() as u32;
            expected[24..28].copy_from_slice(&length.to_le_bytes());
            let used =
                k::ja_admit_source(s.as_bytes(), 0, 0, &mut t, &mut cooked, &mut dst).unwrap();
            assert_eq!(used, length, "{n} bytes ending {suffix:?}");
            assert_eq!(&dst[..used as usize], expected);
            ncases += 1;
        }
    }
    println!("{ncases} large source vectors passed");
}

// Exactly fill and then cross the initial token loan with punctuation,
// including template chunks that publish two rows in one step.
fn dense() {
    for suffix in [
        "", "!", "!!", "!!!", "!!!!", "!!!!!", "``", "!!!``", "!!!!``",
    ] {
        let s = "!".repeat(8192) + suffix;
        let mut t = vec![0; 8196 * 9];
        let mut b = vec![0; s.len()];
        let mut d = [0; 28];
        let len = k::ja_admit_source(s.as_bytes(), 0, 0, &mut t, &mut b, &mut d).unwrap();
        if !suffix.is_empty() {
            assert_eq!(len, 3);
            t.resize(8204 * 9, 0);
            assert_eq!(
                k::ja_admit_source(s.as_bytes(), 0, 0, &mut t, &mut b, &mut d),
                Ok(28)
            );
        } else {
            assert_eq!(len, 28);
        }
        let r = admit_source(&s, ModuleOrigin::AppAuthored, Default::default());
        assert_eq!(d[16], r.passed() as u8);
        assert_eq!(d[20], r.passed_after_trap_rewrite() as u8);
    }
}
