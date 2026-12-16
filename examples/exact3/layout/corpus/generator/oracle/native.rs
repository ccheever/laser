mod k {
    include!(concat!(env!("LC_LIB"), "/generator.rs"));
}
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        if mode.starts_with("variety-") {
            let corpus = ranges::CORPORA[1];
            let set = ranges::Set::Development;
            assert_eq!(
                adapter::variety(corpus, set),
                generate::variety(corpus, set),
                "variety bypass"
            );
            return;
        }
        if mode == "labels-skip" {
            check_labels(6000);
            return;
        }
    }
    let mut counts = [0; 19];
    let mut w = vec![0; 16];
    let mut dst = vec![];
    let mut expected = vec![];
    let mut labels = 0;
    for seed in 0..19000u64 {
        check_labels(seed);
        let family = generate::Family::for_seed(seed);
        assert_eq!(k::lc_generate_family(seed), Ok(family as u32));
        assert_eq!(
            k::lc_generate_minimum(family as u32),
            Ok(family.minimum_admitted() as u32)
        );
        let mut label = [0; 128];
        let n = k::lc_generate_stratum(seed, &mut label).unwrap() as usize;
        assert_eq!(
            &label[..n],
            generate::stratum(seed).unwrap_or("").as_bytes(),
            "seed {seed}"
        );
        let n = k::lc_generate_refusal(family as u32, &mut label).unwrap() as usize;
        assert_eq!(&label[..n], family.refusal().unwrap_or("").as_bytes());
        labels += 1;
        let node = generate::generate(seed);
        assert_eq!(
            adapter::generate(seed),
            node,
            "generation bypass at seed {seed}"
        );
        expected.clear();
        ordered(&node, 0, &mut expected);
        dst.resize(expected.len(), 0);
        let n = loop {
            let n = k::lc_generate_generate(seed, &mut w, &mut dst).unwrap();
            if n != -1 || w.len() > expected.len() * 10 + 4096 {
                break n;
            }
            w.resize(w.len() * 2, 0);
        };
        if n != expected.len() as i64 || dst != expected {
            let i = dst
                .iter()
                .zip(&expected)
                .position(|(a, b)| a != b)
                .unwrap_or(dst.len());
            let r = i.saturating_sub(12)..(i + 15).min(dst.len());
            panic!(
                "seed {seed} returned {n}, expected {} at {i} expected {:?} got {:?}",
                expected.len(),
                &expected[r.clone()],
                &dst[r]
            );
        }
        let mut scratch = vec![0; node.count() * 9];
        assert_eq!(
            k::lc_generate_probe_refusal(&dst, &mut scratch).unwrap(),
            refusal(&node),
            "seed {seed}"
        );
        counts[family as usize] += 1;
    }
    println!(
        "{}",
        serde_json::json!({"families":counts,"labels":labels,"variety":varieties()})
    );
}

fn check_labels(seed: u64) {
    let family = generate::Family::for_seed(seed);
    assert_eq!(adapter::family(seed), family, "family bypass");
    assert_eq!(
        adapter::family_text(family),
        family.to_string(),
        "label bypass"
    );
    assert_eq!(adapter::refusal(family), family.refusal());
    assert_eq!(adapter::strata(family), family.strata());
    assert_eq!(adapter::stratum(seed), generate::stratum(seed));
}

fn varieties() -> usize {
    let mut comparisons = 0;
    for &corpus in ranges::CORPORA {
        for set in ranges::Set::BOTH {
            let expected = generate::variety(corpus, set);
            assert_eq!(
                adapter::variety(corpus, set),
                expected,
                "variety {corpus:?} {set:?}"
            );
            let mut keys: [Vec<u8>; 3] = Default::default();
            let mut ends: [Vec<u32>; 3] = Default::default();
            for seed in corpus.seeds(set) {
                let node = adapter::generate(seed);
                for (j, key) in [
                    node.html(),
                    ledger::shape(&node, true),
                    ledger::shape(&node, false),
                ]
                .into_iter()
                .enumerate()
                {
                    keys[j].extend(key.bytes());
                    ends[j].push(keys[j].len() as u32);
                }
            }
            for j in 0..3 {
                let mut slots = vec![0; ends[j].len() * 4];
                let got = k::lc_generate_variety(&keys[j], &ends[j], &mut slots).unwrap();
                assert_eq!(got, expected[j] as i64, "{corpus:?} {set:?} {j}");
                comparisons += 1;
            }
        }
    }
    comparisons
}
