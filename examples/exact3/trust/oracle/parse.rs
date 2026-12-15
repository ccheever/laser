// Status numbers also identify the exact detail string on the K boundary.
fn detail(e: &TrustError) -> u32 {
    use TrustError::*;
    let s = match e {
        Oversized { .. } => return 1,
        Malformed { detail, .. }
        | InvalidPolicy { detail }
        | TimestampBindingMismatch { detail } => *detail,
        _ => panic!("{e:?}"),
    };
    let messages = [
        "",
        "",
        "invalid UTF-8",
        "CR is forbidden; use LF",
        "missing signature separator",
        "malformed signature line",
        "signature missing fields",
        "invalid key_id hex",
        "invalid sig hex",
        "too many signature entries",
        "no signatures present",
        "header mismatch",
        "truncated payload",
        "missing field separator",
        "unexpected or empty field",
        "invalid u64",
        "invalid u8",
        "invalid sha256 hex",
        "unexpected trailing field",
        "key count exceeds MAX_ROLE_KEYS",
        "inconsistent optional role threshold",
        "invalid role threshold or empty key set",
        "truncated key list",
        "malformed key entry",
        "invalid pubkey hex",
        "key_id does not match sha256(pubkey)",
        "keys must be strictly sorted and unique",
        "invalid domain or channel",
        "root version must be >= 1",
        "expires_at must exceed issued_at",
        "invalid automated max_age",
        "automated freshness max_age must be 1..=86400 seconds",
        "invalid signed-head max_age",
        "signed-head max_age must be 1..=90 days",
        "unknown freshness policy",
        "max_targets_validity must be 1..=90 days",
        "invalid target or commit",
        "duplicate or misordered core_sha256",
        "bad core_sha256",
        "duplicate qualification_sha256",
        "bad qualification_sha256",
        "unknown critical field in targets",
        "root version overflow",
        "timestamp targets_sequence disagrees with targets.sequence",
        "timestamp targets_sha256 disagrees with targets envelope digest",
    ];
    messages.iter().position(|x| *x == s).unwrap() as u32
}
fn parse_case(role: u32, s: &[u8]) {
    let limit = match role {
        1 => ROOT_LIMIT,
        2 => TARGETS_LIMIT,
        3 => TIMESTAMP_LIMIT,
        _ => 10000,
    };
    let name = ["env", "root", "targets", "timestamp"][role as usize];
    let oracle = match role {
        1 => parse_root(s).map(|(e, m)| (e, serialize_root(&m))),
        2 => parse_targets(s).map(|(e, m)| (e, serialize_targets(&m))),
        3 => parse_timestamp(s).map(|(e, m)| (e, serialize_timestamp(&m))),
        _ => parse_envelope(s, name, limit).map(|e| {
            let p = e.payload.to_owned();
            (e, p)
        }),
    };
    let mut meta = [99; 32];
    let mut bin = [88; 3168];
    let code = k::trust_parse(s, role, limit as u32, &mut meta, &mut bin).unwrap();
    match oracle {
        Err(e) => {
            if let TrustError::Oversized { role, limit: l } = e {
                assert_eq!((name, limit), (role, l));
            }
            if let TrustError::Malformed { role, .. } = e {
                assert_eq!(name, role);
            }
            assert_eq!(code, detail(&e), "{e:?} {}", String::from_utf8_lossy(s));
            assert_eq!(meta, [99; 32]);
            assert_eq!(bin, [88; 3168]);
        }
        Ok((e, canonical)) => {
            assert_eq!(code, 0, "{} {}", name, String::from_utf8_lossy(s));
            assert_eq!(
                meta[..3],
                [
                    role as u64,
                    e.payload.len() as u64,
                    e.signatures.len() as u64
                ]
            );
            let mut dst = vec![0u8; 20000];
            let encode: Option<fn(&[u8], &[u64], &[u8], &mut [u8]) -> Result<u32, k::LaserError>> =
                match role {
                    1 => Some(k::trust_serialize_root),
                    2 => Some(k::trust_serialize_targets as _),
                    3 => Some(k::trust_serialize_timestamp as _),
                    _ => None,
                };
            if let Some(write) = encode {
                assert_eq!(
                    write(s, &meta, &bin, &mut dst[..canonical.len() - 1]).unwrap(),
                    0
                );
                let n = write(s, &meta, &bin, &mut dst).unwrap() as usize;
                assert_eq!(&dst[..n], canonical.as_bytes());
            }
            let n = k::trust_encode_envelope(&s[..meta[1] as usize], &bin, meta[2] as u32, &mut dst)
                .unwrap() as usize;
            assert_eq!(
                &dst[..n],
                encode_envelope(e.payload, &e.signatures).as_bytes()
            );
        }
    }
}
fn parse_cases() {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let pair = Ed25519KeyPair::from_seed_unchecked(&[13; 32]).unwrap();
    let public_key = pair.public_key().as_ref().try_into().unwrap();
    let entry = PublicKeyEntry {
        key_id: key_id(&public_key),
        public_key,
    };
    let role = RoleKeys {
        threshold: 1,
        keys: vec![entry.clone()],
    };
    let domain = "x:y".to_string();
    let channel = "stable".to_string();
    let root = RootMetadata {
        domain: domain.clone(),
        channel: channel.clone(),
        version: 1,
        issued_at: 1,
        expires_at: u64::MAX,
        freshness: FreshnessPolicy::Automated {
            max_age_secs: 86400,
        },
        max_targets_validity: 123,
        root: role.clone(),
        targets: role.clone(),
        timestamp: role,
    };
    let targets = TargetsMetadata {
        domain: domain.clone(),
        channel: channel.clone(),
        sequence: 0,
        issued_at: 1,
        expires_at: 2,
        target: "abc".into(),
        commit: "a/b".into(),
        manifest_sha256: [1; 32],
        manifest_bytes: u64::MAX,
        core_sha256: Some([2; 32]),
        qualification_sha256: Some([3; 32]),
    };
    let stamp = TimestampMetadata {
        domain,
        channel,
        timestamp_seq: 0,
        issued_at: 1,
        expires_at: 2,
        targets_sequence: u64::MAX,
        targets_sha256: [4; 32],
    };
    let sig = SignatureEntry {
        key_id: entry.key_id,
        signature: [170; 64],
    };
    let mut count = 0;
    let mut check = |role, s: &[u8]| {
        parse_case(role, s);
        count += 1;
    };
    let mut seed = 237u32;
    for (i, p) in [
        "hello 日本".into(),
        serialize_root(&root),
        serialize_targets(&targets),
        serialize_timestamp(&stamp),
    ]
    .into_iter()
    .enumerate()
    {
        let role = i as u32;
        for n in [0, 1, 2, 16, 17] {
            check(role, encode_envelope(&p, &vec![sig.clone(); n]).as_bytes());
        }
        let base = encode_envelope(&p, &[sig.clone()]);
        check(role, base.trim_end().as_bytes());
        for (a, b) in [
            (" 1\n", " +0001\n"),
            (" 1\n", " 18446744073709551616\n"),
            ("root_keys 1", "root_keys 9"),
            ("root_threshold 1", "root_threshold 256"),
            ("automated:86400", "signed-head:7776000"),
            ("automated:86400", "automated:86401"),
            ("target abc", "target !"),
            ("sig ", "sig x"),
            ("sig ", "sig"),
            ("---", "---\r"),
            ("core_sha256 ", "core_sha256 f"),
            ("\n---", "\nextra x\n---"),
        ] {
            check(role, base.replace(a, b).as_bytes());
        }
        for _ in 0..384 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut bad = base.as_bytes().to_vec();
            let j = seed as usize % bad.len();
            if seed % 5 == 0 {
                bad.truncate(j)
            } else {
                bad[j] = (seed >> 24) as u8
            }
            check(role, &bad);
        }
        let max = [10000, 8192, 16384, 2048][i];
        for n in [max - 1, max, max + 1] {
            check(role, &vec![0xff; n]);
        }
    }
    println!("{count} parser comparisons passed");
}
