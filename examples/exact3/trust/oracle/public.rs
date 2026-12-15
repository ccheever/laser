// Compiled after the explorer's helpers and cases.rs, against the unmodified
// crate and against the adapter. Every row holds a whole public result or the
// message of a panic; the verifier calls are printed in order.
struct Traced;
impl Ed25519Verifier for Traced {
    fn verify(&self, key: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        println!("callback {:?} {:?} {:?}", key, msg, sig);
        RingEd25519Verifier.verify(key, msg, sig)
    }
}
struct Yes;
impl Ed25519Verifier for Yes {
    fn verify(&self, key: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        println!("callback {:?} {:?} {:?}", key, msg, sig);
        true
    }
}
#[test]
fn public_states() {
    let mut rows = public_cases(&Traced);
    macro_rules! probe {
        ($name:expr, $value:expr) => {{
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| format!("{:?}", $value)));
            let text = result.unwrap_or_else(|payload| {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                format!("PANIC {message}")
            });
            println!("callback end of {}", $name);
            rows.push(format!("{} {}", $name, text));
        }};
    }
    let (a, b, t, u) = (kp(11), kp(12), kp(13), kp(14));
    let p = VerifierPolicy::default();
    let now = Some(101);
    let head = make_root(
        1,
        100,
        2000,
        FreshnessPolicy::SignedHead { max_age_secs: 300 },
        &[&a, &b],
        &[&t, &u],
        &[],
        &[&a, &b],
    );
    let built = verify_root_chain(&initial_state(head, 100), now, &[], &Traced, p).unwrap();
    let one = make_targets(1, 100, 300, "a", &[&t]);
    let two = make_targets(1, 100, 300, "a", &[&t, &u]);

    // Rust adds one to the caller's count before each verifier call. Built
    // with overflow checks, as these probes are, that add panics.
    let mut r = built.clone();
    r.counts.total_sig_checks = usize::MAX;
    probe!("count-overflows-at-first", verify_release(&r, now, None, &one, &Traced, p));
    r.counts.total_sig_checks = usize::MAX - 1;
    r.root.targets.threshold = 2;
    probe!("count-overflows-at-second", verify_release(&r, now, None, &two, &Traced, p));
    probe!("count-at-limit", verify_release(&r, now, None, &one, &Traced, p));

    // Two signatures from one key under a verifier that accepts everything.
    let payload = exact_trust::parse_targets(&one).unwrap().0.payload;
    let twice = encode_envelope(
        payload,
        &[1, 2].map(|i| SignatureEntry {
            key_id: pub_entry(&t).key_id,
            signature: [i; 64],
        }),
    );
    let mut r = built.clone();
    r.root.targets.threshold = 2;
    probe!(
        "one-key-two-sigs-yes",
        verify_release(&r, now, None, twice.as_bytes(), &Yes, p)
    );
    probe!(
        "one-key-two-sigs-update",
        verify_update(&built.next_state, now, &[], None, twice.as_bytes(), &Yes, p)
    );
    std::fs::write(std::env::var("PUBLIC_OUT").unwrap(), rows.join("\n") + "\n").unwrap();
}
