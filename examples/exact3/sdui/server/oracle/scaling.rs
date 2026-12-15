// Check the full outputs on increasing adversarial shapes. Timings are
// observations only. The shared machine cannot support a speed threshold.
use ss_bindings::{ffi, routes::ffi as hub};
use std::time::Instant;

fn chain(n: usize) -> u128 {
    let mut s = format!("{}x", "x+".repeat(n)).into_bytes();
    let mut out = vec![0; 4 * s.len() + 8];
    let t = Instant::now();
    let size = s.len() as u32;
    let r = ffi::ss_parse_formula(&mut s, size, b"x", &[1, 0, 1 << 32], false, &mut out).unwrap();
    let ns = t.elapsed().as_nanos();
    assert_eq!(r, ((4 * n + 2) as u64) << 32);
    assert!(out[..2 * n].chunks_exact(2).all(|x| x == [5, 0]));
    assert!(out[2 * n..4 * n + 2].chunks_exact(2).all(|x| x == [1, 0]));
    ns
}

fn directory(n: usize) -> u128 {
    let mut keys = vec![0; n * 24];
    let mut dir = vec![0; 3 + n * 5];
    let mut names: Vec<_> = (0..n).map(|i| format!("prefix/λ{i:08}")).collect();
    // Include prefixes, the empty key and embedded zero bytes.
    names[..5].clone_from_slice(&["", "a", "a\0", "a\0b", "ab"].map(String::from));
    let t = Instant::now();
    for (i, name) in names.iter().enumerate() {
        assert_eq!(
            hub::ss_channel_enter(name.as_bytes(), &mut keys, &mut dir).unwrap(),
            (1 << 32) + i as u64 + 1
        );
    }
    let ns = t.elapsed().as_nanos();
    for (i, name) in names.iter().enumerate().rev() {
        let id = hub::ss_channel_find(name.as_bytes(), &keys, &dir).unwrap();
        assert_eq!(id as usize, i + 1);
        assert_eq!(
            hub::ss_channel_enter(name.as_bytes(), &mut keys, &mut dir).unwrap(),
            u64::from(id)
        );
    }
    assert_eq!(dir[1] as usize, n);
    ns
}

fn manifest(n: usize) -> u128 {
    let end = (n + 5) as u64;
    let mut input = vec![5, 5, end, end, end];
    let mut text = Vec::new();
    for i in (0..n).rev() {
        input.push((8 << 32) | text.len() as u64);
        text.extend(format!("{i:08}").bytes());
    }
    let mut pool = vec![0; text.len()];
    let mut m = vec![0; 4 * input.len() + 7];
    let t = Instant::now();
    let r = ffi::ss_envelope_manifest_from_plan(&text, &input, &mut pool, &mut m, &mut []).unwrap();
    let ns = t.elapsed().as_nanos();
    assert_eq!(r as usize & 0xffffffff, text.len());
    assert_eq!(m[2] - m[1], n as u64);
    for i in 0..n {
        assert_eq!(m[7 + i], (8 << 32) | (8 * (n - i - 1)) as u64);
    }
    ns
}

pub fn measure() {
    let mut csv = String::from("items,chain_ns,channel_insert_ns,reverse_theme_ns\n");
    for n in [100, 500, 1000, 2000, 5000] {
        let mut samples = [0u128; 3];
        for (out, f) in samples.iter_mut().zip([chain, directory, manifest]) {
            let mut times = [0; 5];
            for value in &mut times {
                *value = f(n);
            }
            times.sort_unstable();
            *out = times[2];
        }
        csv.push_str(&format!(
            "{n},{},{},{}\n",
            samples[0], samples[1], samples[2]
        ));
    }
    std::fs::write("oracle/scaling.csv", csv).unwrap();
}
