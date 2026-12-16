include!(concat!(env!("K_ABI"), "/term.rs"));
fn bytes(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect()
}
fn words(b: &[u8]) -> Vec<u32> {
    b.chunks_exact(4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .collect()
}
// The compiled list as the adapter receives it: through the shared
// cl_emit_warnings, one row per span of the 18-table layout, root first.
fn emitted(m: &[u64], b: &[u8], spans: &[u32], name: &str) -> Vec<u8> {
    assert!(spans.len() >= 41 && spans[5] == 41 && (spans.len() - 41) % 4 == 0, "{name}");
    let mut rows = vec![0, spans[1], spans[2], spans[3], spans[4], 0];
    for (k, s) in spans[41..].chunks_exact(4).enumerate() {
        rows.extend([k as u32 + 1, s[0], s[1], s[2], s[3], 0]);
    }
    let n = m[55] as usize;
    let (mut sites, mut words, mut text) = (vec![0; 1 + 4 * n], vec![0; 9 * n], vec![0; b.len() + 64 * n]);
    assert_eq!(cl_termination_emit(m, b, &rows, &mut sites, &mut words, &mut text).unwrap(), 0, "{name}");
    assert_eq!(sites[0] as usize, n, "{name}");
    let mut got = Vec::from(sites[0].to_le_bytes());
    let mut s = m[53] as usize;
    for i in 0..n {
        let d = &words[9 * i..9 * i + 9];
        let r = m[s + 1] as usize;
        let handler = if m[r + 1] == 3 { m[r + 3] } else { 0 };
        let site = &sites[1 + 4 * i..5 + 4 * i];
        assert_eq!([site[0], site[1], site[2]].map(u64::from), [m[r + 1], m[r + 2], handler], "{name}");
        assert_eq!(rows[6 * site[3] as usize..6 * site[3] as usize + 5], [site[3], d[4], d[5], d[6], d[7]], "{name}");
        for w in &d[4..8] {
            got.extend(w.to_le_bytes());
        }
        got.extend((d[1] - d[0]).to_le_bytes());
        got.extend((d[3] - d[2]).to_le_bytes());
        got.extend(&text[d[0] as usize..d[1] as usize]);
        got.extend(&text[d[2] as usize..d[3] as usize]);
        s = m[s] as usize;
    }
    assert_eq!(s, 0, "{name}");
    got
}
fn main() {
    let mut total = 0;
    let mut files: Vec<String> = std::env::args().skip(1).collect();
    if files.is_empty() {
        files.push("plans.txt".into());
    }
    let text: String = files.iter().map(|f| std::fs::read_to_string(f).unwrap()).collect();
    for line in text.lines() {
        let mut it = line.split(' ');
        let name = it.next().unwrap();
        let mode = it.next().unwrap().parse().unwrap();
        let mut take = || bytes(it.next().unwrap());
        let p = words(&take());
        let text = take();
        let code = take();
        let expected: Vec<_> = take()
            .chunks_exact(8)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let spans = words(&take());
        let warnings = take();
        let mut m = vec![0; 256];
        loop {
            let status = cl_termination_check(&mut m, &p, &text, &code, mode, 0)
                .unwrap_or_else(|e| panic!("{name}: {e:?} capacity {}", m.len()));
            if status == 0 {
                break;
            }
            assert_eq!(status, 2, "{name}");
            assert!(m.len() < 1 << 24);
            m.resize(m.len() * 2, 0);
        }
        let mut direct = vec![0; m.len()];
        assert_eq!(
            cl_termination_check_with_render_bindings(&mut direct, &p, &text, &code, mode == 1)
                .unwrap(),
            0
        );
        assert_eq!(
            direct[..m[20] as usize],
            m[..m[20] as usize],
            "render mode {name}"
        );
        if mode == 1 {
            direct.fill(0);
            assert_eq!(
                cl_termination_check_new(&mut direct, &p, &text, &code).unwrap(),
                0
            );
            assert_eq!(
                direct[..m[20] as usize],
                m[..m[20] as usize],
                "Check::new {name}"
            );
        }
        let mut d = vec![m[38], m[50], m[33]];
        for i in 0..14 {
            d.extend([m[64 + i], m[80 + i]]);
        }
        let mut s = m[31] as usize;
        while s != 0 {
            d.extend(&m[s + 1..s + 4]);
            for j in 4..6 {
                let q = m[s + j] as usize;
                let root = m[q + 6] as usize;
                if root == 0 {
                    d.extend([0, m[q + 5]])
                } else if m[root] == 0 {
                    d.extend([1, m[root + 2]])
                } else {
                    let start = m[root + 4] as usize;
                    d.extend([2, m[root + 5]]);
                    d.extend(&m[start..start + m[root + 5] as usize])
                }
            }
            s = m[s] as usize;
        }
        if d != expected {
            let i = d
                .iter()
                .zip(&expected)
                .position(|(a, b)| a != b)
                .unwrap_or(d.len().min(expected.len()));
            panic!(
                "{name} at {i} K {:?} Rust {:?}",
                &d[i..d.len().min(i + 10)],
                &expected[i..expected.len().min(i + 10)]
            );
        }
        let mut got = Vec::new();
        for rows in [false, !spans.is_empty()] {
            let mut a = m.clone();
            let mut b = vec![0; warnings.len() * 2 + 256];
            a.resize(m.len() + warnings.len() + 1024, 0);
            assert_eq!(
                cl_termination_check_warnings(&mut a, &mut b, &p, &text, &spans, rows, 0).unwrap(),
                0
            );
            if got.is_empty() && mode == 1 {
                let mut scratch = vec![0; a.len()];
                let mut out = vec![0; b.len()];
                let status = if spans.is_empty() {
                    cl_termination_plan_warnings(&mut scratch, &mut out, &p, &text, &code)
                } else {
                    cl_termination_plan_warnings_mapped(
                        &mut scratch,
                        &mut out,
                        &p,
                        &text,
                        &code,
                        &spans,
                    )
                };
                assert_eq!(status.unwrap(), 0);
                assert_eq!(scratch[55], a[55]);
                assert_eq!(out, b, "plan warnings {name}");
                scratch.fill(0);
                out.fill(0);
                assert_eq!(
                    cl_termination_append_warnings(
                        &mut scratch,
                        &mut out,
                        &p,
                        &text,
                        &code,
                        &spans,
                        true
                    )
                    .unwrap(),
                    0
                );
                assert_eq!(scratch[55], a[55]);
                assert_eq!(out, b, "append warnings {name}");
            }
            got.extend(u32::try_from(a[55]).unwrap().to_le_bytes());
            let mut s = a[53] as usize;
            while s != 0 {
                let span = a[s + 3] as usize;
                let id = if a[s + 2] == 0 {
                    "lower-termination-bound"
                } else {
                    "unbounded-render-rows"
                };
                for i in 0..4 {
                    got.extend(if span == 0 { 0 } else { spans[span + i] }.to_le_bytes())
                }
                let msg = a[s + 4];
                got.extend(u32::try_from(id.len()).unwrap().to_le_bytes());
                got.extend((msg as u32).to_le_bytes());
                got.extend(id.as_bytes());
                let start = (msg >> 32) as usize;
                got.extend(&b[start..start + (msg as u32) as usize]);
                s = a[s] as usize;
            }
        }
        if got != warnings {
            let j = got
                .iter()
                .zip(&warnings)
                .position(|(a, b)| a != b)
                .unwrap_or(got.len().min(warnings.len()));
            panic!(
                "{name} warnings {j} K {:?} Rust {:?}",
                String::from_utf8_lossy(&got[j..got.len().min(j + 250)]),
                String::from_utf8_lossy(&warnings[j..warnings.len().min(j + 250)])
            );
        }
        // A compiled contract: the compiler's own termination warnings,
        // mapped through the checked root's spans as well.
        if let Some(field) = it.next() {
            let checked = words(&bytes(field));
            let compiled = bytes(it.next().unwrap());
            let mut scratch = vec![0; m.len() + compiled.len() + 1024];
            let mut out = vec![0; compiled.len() * 2 + 256];
            loop {
                let status = cl_termination_append_warnings(
                    &mut scratch,
                    &mut out,
                    &p,
                    &text,
                    &code,
                    &checked,
                    true,
                )
                .unwrap();
                if status == 0 {
                    break;
                }
                assert_eq!(status, 2, "{name}");
                scratch = vec![0; scratch.len() * 2];
                out = vec![0; out.len() * 2];
            }
            let got = emitted(&scratch, &out, &checked, &name);
            if got != compiled {
                let j = got
                    .iter()
                    .zip(&compiled)
                    .position(|(a, b)| a != b)
                    .unwrap_or(got.len().min(compiled.len()));
                panic!(
                    "{name} compiled warnings {j} K {:?} Rust {:?}",
                    String::from_utf8_lossy(&got[j..got.len().min(j + 250)]),
                    String::from_utf8_lossy(&compiled[j..compiled.len().min(j + 250)])
                );
            }
        }
        println!(
            "{name} {} {} {} {} {}",
            m[33],
            m[20],
            m[22],
            warnings.len(),
            spans.len()
        );
        total += m[33];
    }
    println!("{total} sites");
}
