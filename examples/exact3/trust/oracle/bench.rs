fn bench(mode: &str) {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let signer = Ed25519KeyPair::from_seed_unchecked(&[5; 32]).unwrap();
    let public_key = signer.public_key().as_ref().try_into().unwrap();
    let key_id = key_id(&public_key);
    let role = RoleKeys {
        threshold: 1,
        keys: vec![PublicKeyEntry {
            key_id: key_id.clone(),
            public_key,
        }],
    };
    let sign = |payload: String| {
        encode_envelope(
            &payload,
            &[SignatureEntry {
                key_id: key_id.clone(),
                signature: signer.sign(payload.as_bytes()).as_ref().try_into().unwrap(),
            }],
        )
        .into_bytes()
    };
    let domain = "site".to_string();
    let channel = "stable".to_string();
    let root_bytes = sign(serialize_root(&RootMetadata {
        domain: domain.clone(),
        channel: channel.clone(),
        version: 1,
        issued_at: 1,
        expires_at: 500,
        freshness: FreshnessPolicy::SignedHead { max_age_secs: 300 },
        max_targets_validity: 300,
        root: role.clone(),
        targets: role,
        timestamp: RoleKeys {
            threshold: 0,
            keys: vec![],
        },
    }));
    let tg = sign(serialize_targets(&TargetsMetadata {
        domain: domain.clone(),
        channel: channel.clone(),
        sequence: 42,
        issued_at: 51,
        expires_at: 300,
        target: "arm".into(),
        commit: "abc".into(),
        manifest_sha256: [1; 32],
        manifest_bytes: 860,
        core_sha256: None,
        qualification_sha256: None,
    }));
    let state = TrustState {
        domain,
        channel,
        root_version: 1,
        root_bytes,
        timestamp_seq_floor: 0,
        timestamp_sha256: None,
        timestamp_floor_keys: None,
        targets_seq_floor: 0,
        targets_sha256: [0; 32],
        time_floor: 1,
    };
    let p = VerifierPolicy::default();
    let d = packet(3, &state, Some(100), &[], None, &tg, p, Default::default());
    let mut reply = [0; 17];
    let mut dst = vec![0; 16480];
    let mut checksum = 0;
    let start = std::time::Instant::now();
    for _ in 0..128 {
        if mode == "k" {
            assert_eq!(k::trust_dispatch(&d, &[], &mut reply, &mut dst).unwrap(), 0);
            checksum += reply[8] + reply[9] + reply[14] + u64::from(std::hint::black_box(&dst)[32]);
        } else {
            let result =
                verify_update(&state, Some(100), &[], None, &tg, &RingEd25519Verifier, p).unwrap();
            let x = std::hint::black_box(&result);
            checksum += x.next_state.targets_seq_floor
                + x.next_state.time_floor
                + x.counts.total_sig_checks as u64
                + u64::from(x.targets_sha256[0]);
        }
    }
    println!("{} {checksum}", start.elapsed().as_nanos());
}
