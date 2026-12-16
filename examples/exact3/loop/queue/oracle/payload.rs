// The stock functions come from the pinned private module. The ABI is
// generated once in the disposable Cargo example.
fn payloads(count: usize) -> usize {
    use std::hint::black_box;
    use std::time::Duration;
    let mut seed = 0xe8a2f431u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let mut dst = [0u8; 2048];
    let mut pool = [0u8; 1024];
    let atoms = [
        "",
        "ownership: x",
        "interrupted:",
        "check-failed:",
        "merge-conflict:\t",
        "table-schema:",
        "message: hi",
        "\0",
        "\n",
        "\r\n",
        "\u{001f}",
        "\"λ",
        "\\☃",
        "💡",
        "a",
    ];
    let samples = [
        0u64,
        (-0.0f64).to_bits(),
        1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8000000001248,
        0x7ff0000000000001,
        f64::MAX.to_bits(),
    ];
    for (index, bits) in samples.into_iter().enumerate() {
        let mut rows = [0u64; 10];
        rows[4] = 1;
        rows[5] = black_box(bits);
        let written = k::lo_queue_json(3, &rows, b"", b"", &mut dst).unwrap();
        let expected =
            serde_json::to_vec(&serde_json::json!({"merge":f64::from_bits(bits)})).unwrap();
        assert_eq!(
            &dst[..written as usize],
            expected,
            "float {index} {bits:016x}"
        );
        assert_eq!(rows[5], bits);
    }
    let mut completed = 0;
    for i in 0..count {
        let mut rows = [0u64; 32];
        let phase = 90 + (next() % 5) as u32;
        let sec = match i % 8 {
            0 => u64::MAX,
            1 => next(),
            2 => next() >> 10,
            3 => 1 << 63,
            _ => next() % 1000,
        };
        let ns = (next() % 1_000_000_000) as u32;
        assert!(k::lo_queue_stamp(phase, sec, ns, &mut rows).unwrap());
        let reference = Duration::new(sec, ns).as_secs_f64();
        assert_eq!(
            rows[phase as usize - 85],
            reference.to_bits(),
            "{i} {sec} {ns}"
        );
        let names = [
            "merge",
            "authorization",
            "integration",
            "gate",
            "ref_update",
        ];
        let printed = k::lo_queue_json(3, &rows, b"", b"", &mut dst).unwrap();
        let expected =
            serde_json::to_vec(&serde_json::json!({(names[phase as usize-90]):reference})).unwrap();
        assert_eq!(&dst[..printed as usize], expected, "clock {i} {sec} {ns}");
        let mut raw = Vec::new();
        for _ in 0..next() % 9 {
            raw.extend_from_slice(atoms[next() as usize % atoms.len()].as_bytes());
        }
        raw.push(i as u8);
        let code = k::lo_queue_json(4, &rows, b"", &raw, &mut dst).unwrap();
        let ret = k::lo_queue_add(0, false, &raw, &mut rows, &mut pool).unwrap();
        let s = match std::str::from_utf8(&raw) {
            Ok(s) => {
                assert_eq!(ret, 0, "{i} {raw:?}");
                assert_eq!(
                    &dst[..code as usize],
                    serde_json::to_vec(s).unwrap(),
                    "{i} {s:?}"
                );
                s.to_owned()
            }
            Err(_) => {
                assert_eq!(code, u64::MAX, "{i} {raw:?}");
                assert_eq!((ret, rows[0], rows[1]), (3, 0, 0));
                let s = String::from_utf8_lossy(&raw).into_owned();
                assert_eq!(
                    k::lo_queue_add(0, false, s.as_bytes(), &mut rows, &mut pool).unwrap(),
                    0
                );
                s
            }
        };
        for tag in [1, 2, 3] {
            assert_eq!(
                k::lo_queue_add(tag, false, s.as_bytes(), &mut rows, &mut pool).unwrap(),
                0
            );
        }
        assert_eq!(rows[0], 3, "replay {i} {s:?}");
        for code in [1, 2] {
            let n = k::lo_queue_json(code, &rows, &pool, b"", &mut dst).unwrap();
            assert_eq!(
                &dst[..n as usize],
                serde_json::to_vec(&[&s]).unwrap(),
                "{i} {s:?}"
            );
        }
        let overridden = i % 2 == 0;
        assert_eq!(
            k::lo_queue_add(4, overridden, b"", &mut rows, &mut pool).unwrap(),
            0
        );
        let mut failures = vec![s.clone()];
        if !overridden {
            failures.push(format!("ownership: {s}; ask the row's owner to submit, or provide --owner-override with a reason"));
        }
        let n = k::lo_queue_summary(rows[2] as u32, &mut dst).unwrap();
        assert_eq!(
            &dst[..n as usize],
            refusal_summary(&failures).unwrap().as_bytes(),
            "{i} {s:?}"
        );
        let mut cursor = [0];
        for reason in failures {
            let n = k::lo_queue_next(0, &rows, &pool, &mut cursor, &mut dst).unwrap();
            let expected = if refusal_kind(&reason).is_some() {
                reason
            } else {
                format!("check-failed: {reason}")
            };
            assert_eq!(&dst[..n as usize], expected.as_bytes(), "{i} {s:?}");
        }
        assert_eq!(
            k::lo_queue_next(0, &rows, &pool, &mut cursor, &mut dst).unwrap(),
            u64::MAX
        );
        let status = i as u32 % 4;
        let success = status == 0;
        let answer = k::lo_queue_merge_result(status, success, s.as_bytes(), &mut dst).unwrap();
        let (tag, body) = match (status, s.lines().next()) {
            (1, _) => (
                65,
                format!(
                    "merge-conflict: resolve the named paths on the submission and retry: {}",
                    s.trim()
                ),
            ),
            (0, None) => (
                67,
                "git merge-tree returned no tree; retry the merge".into(),
            ),
            (0, Some(t)) => (0, t.to_string()),
            _ => (
                66,
                format!(
                    "git merge-tree failed; fix the Git diagnostic: {}",
                    s.trim()
                ),
            ),
        };
        assert_eq!(answer >> 32, tag, "{i} {s:?}");
        assert_eq!(&dst[..answer as u32 as usize], body.as_bytes(), "{i} {s:?}");
        let a = atoms[next() as usize % atoms.len()];
        let b = atoms[next() as usize % atoms.len()];
        assert_eq!(
            k::lo_queue_timing_conflict(status, s.as_bytes(), a.as_bytes(), b.as_bytes()).unwrap(),
            status == 2 && s != a && s != b
        );
        completed += 1;
    }
    completed
}
