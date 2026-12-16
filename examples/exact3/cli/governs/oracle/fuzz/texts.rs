// Citations, numbers and governing patterns: `cite::scan`, `record::is_number`,
// `Pattern::is_dir`, `contains` and `within`, and `Copy::touches`.
use super::*;

pub(crate) fn gen_cite_input(rng: &mut Rng, idx: usize) -> String {
    let prefixes = [
        "", " ", "\t", "\n", "\r\n", "(", "[", "`", ".", ",", ":", ";", "-", "_", "a", "Z", "0",
        "9", "é", "α", "한", "\u{00a0}", "\x00", "\x07", "\x1f", "LLP", "LLP ", "xLLP ", "_LLP ",
    ];
    let numbers = [
        "", "0", "12", "001", "0001", "1234", "12345", "0001.001", "0001.001.002", "0001.1",
        "0001.1234", "0001.", "0001..001", "0001.001.", "0001a", "0001_", "0001é", "0040.001",
        "9999.999", "0001.002.003.004",
    ];
    let sections = [
        "", " ", " §1", " §1.2", " §1.2.3", " §", " §a", " §1.", " D1", " D12", " D", " Da",
        " step 1", " step 12", " step ", " step  1", " step a", " A1", " B5", " Z99", " A",
        " a1", " A1.2", " §1a", " §1_", " D1_", " B5x", " §1é", "\t§1",
    ];
    let seps = [
        "", " ", ", ", ",", " , ", " and ", " or ", " AND ", " OR ", "; ", " / ", "\n", " and  ",
        " or  ", ", and ", ", or ", " and", " or",
    ];
    let mut s = String::with_capacity(96);
    if idx == 0 {
        return String::new();
    }
    let pieces = 1 + rng.usize(5);
    for _ in 0..pieces {
        s.push_str(rng.pick(&prefixes));
        if rng.bool(4, 5) {
            s.push_str(rng.pick(&["LLP ", "LLP  ", "LLP\t", "llp ", "LLP", "LLP\n"]));
            let chain = 1 + rng.usize(3);
            for c in 0..chain {
                if c > 0 {
                    s.push_str(rng.pick(&seps));
                }
                s.push_str(rng.pick(&numbers));
                s.push_str(rng.pick(&sections));
            }
        }
        s.push_str(rng.pick(&prefixes));
    }
    s
}

pub(crate) fn fuzz_cite(total: usize, threads: usize) -> usize {
    run_parallel("cite::scan", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x1111_0000_0000_0001u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut out = vec![0u32; 4096];
        for idx in start..end {
            let text = gen_cite_input(&mut rng, idx);
            let rust = cite::scan(&text);
            if out.len() < text.len() + 16 {
                out.resize(text.len() + 16, 0);
            }
            let n = gv_scan(text.as_bytes(), &mut out)
                .map_err(|e| format!("idx={idx} K trap {e:?} on {text:?}"))? as usize;
            let k: Vec<cite::Cite> = out[..n]
                .chunks_exact(3)
                .map(|row| {
                    let [s, e, a] = [row[0] as usize, row[1] as usize, row[2] as usize];
                    cite::Cite {
                        number: text[s..e].into(),
                        section: (e < a).then(|| text[e + 1..a].into()),
                        start: s,
                        end: e,
                    }
                })
                .collect();
            if rust != k {
                return Err(format!("idx={idx} input={text:?}\n  rust={rust:?}\n  k   ={k:?}"));
            }
        }
        Ok(())
    })
}

pub(crate) fn gen_number_input(rng: &mut Rng, idx: usize) -> String {
    if idx == 0 {
        return String::new();
    }
    let segs = [
        "", "0", "1", "12", "001", "0001", "1234", "12345", "9999", "00a", "a000", "0000 ",
        " 0000", "٠١٢٣", "０１２３", "0_00", "-000", "+000", "\x00", "0001\n",
    ];
    let parts = 1 + rng.usize(5);
    let mut s = String::new();
    if rng.bool(1, 8) {
        s.push('.');
    }
    for i in 0..parts {
        if i > 0 {
            s.push_str(rng.pick(&[".", "..", "-", "/", " ", ""]));
        }
        if rng.bool(1, 3) {
            let len = rng.usize(7);
            for _ in 0..len {
                let b = b'0' + (rng.usize(10) as u8);
                s.push(b as char);
            }
        } else {
            s.push_str(rng.pick(&segs));
        }
    }
    if rng.bool(1, 8) {
        s.push('.');
    }
    s
}

pub(crate) fn fuzz_is_number(total: usize, threads: usize) -> usize {
    run_parallel("record::is_number", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x2222_0000_0000_0002u64 ^ (tid as u64).wrapping_mul(0x9e37));
        for idx in start..end {
            let s = gen_number_input(&mut rng, idx);
            let r = record::is_number(&s);
            let k = gv_is_number(s.as_bytes())
                .map_err(|e| format!("idx={idx} K trap {e:?} on {s:?}"))?;
            if r != k {
                return Err(format!("idx={idx} input={s:?} rust={r} k={k}"));
            }
        }
        Ok(())
    })
}

pub(crate) fn gen_path(rng: &mut Rng) -> String {
    let atoms = [
        "", "a", "ab", "b", "src", "cli", "governs", "lib.rs", "a-b", "a_b", ".", "..", "é",
        " ", "\x00", "vendor", "taffy", "taffyx",
    ];
    let mut s = String::new();
    if rng.bool(1, 6) {
        s.push('/');
    }
    let segs = rng.usize(5);
    for i in 0..segs {
        if i > 0 {
            s.push_str(rng.pick(&["/", "//", ""]));
        }
        s.push_str(rng.pick(&atoms));
    }
    let trails = rng.usize(4);
    for _ in 0..trails {
        if rng.bool(1, 2) {
            s.push('/');
        }
    }
    s
}

pub(crate) fn fuzz_matches(total: usize, threads: usize) -> usize {
    run_parallel("pattern+touches (gv_matches)", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x3333_0000_0000_0003u64 ^ (tid as u64).wrapping_mul(0x9e37));
        for idx in start..end {
            let a = gen_path(&mut rng);
            let p = if rng.bool(1, 3) {
                let mut q = a.trim_end_matches('/').to_string();
                q.push_str(rng.pick(&["", "/", "/x", "/x/y", "x", "//"]));
                q
            } else {
                gen_path(&mut rng)
            };
            let pat = Pattern { text: a.clone(), line: 1 };
            let copy = GvCopy {
                path: a.clone(),
                from: String::new(),
                oracle: String::new(),
                check: String::new(),
                gate: false,
                file: String::new(),
            };
            let checks = [
                (0u32, pat.is_dir(), gv_matches(a.as_bytes(), b"", 0)),
                (1u32, pat.contains(&p), gv_matches(a.as_bytes(), p.as_bytes(), 1)),
                (2u32, pat.within(&p), gv_matches(a.as_bytes(), p.as_bytes(), 2)),
                (3u32, copy.touches(&p), gv_matches(a.as_bytes(), p.as_bytes(), 3)),
            ];
            for (op, r, kr) in checks {
                let k = kr.map_err(|e| format!("idx={idx} op={op} K trap {e:?} a={a:?} p={p:?}"))?;
                if r != k {
                    return Err(format!("idx={idx} op={op} a={a:?} p={p:?} rust={r} k={k}"));
                }
            }
        }
        Ok(())
    })
}
