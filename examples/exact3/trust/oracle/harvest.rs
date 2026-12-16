use std::cell::RefCell;
fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}
#[derive(Default)]
struct Trace(RefCell<Vec<Vec<u8>>>);
impl Ed25519Verifier for Trace {
    fn verify(&self, k: &[u8; 32], m: &[u8], s: &[u8; 64]) -> bool {
        let ok = RingEd25519Verifier.verify(k, m, s);
        let mut v = vec![ok as u8];
        v.extend(k);
        v.extend(s);
        v.extend(m);
        self.0.borrow_mut().push(v);
        ok
    }
}
fn record_ed(v: &dyn Ed25519Verifier, k: &[u8; 32], m: &[u8], s: &[u8; 64]) -> bool {
    let ok = v.verify(k, m, s);
    println!("ed {} {}{}{}", ok as u8, hex(k), hex(s), hex(m));
    ok
}
fn record_root(s: &[u8]) -> Result<(Envelope<'_>, RootMetadata), TrustError> {
    let r = exact_trust::parse_root(s);
    println!("parse 1 {} {}", r.as_ref().err().map_or(0, detail), hex(s));
    r
}
fn role(s: &str) -> u64 {
    [
        "",
        "root",
        "targets",
        "timestamp",
        "root-prev",
        "root-next",
        "root-self",
    ]
    .iter()
    .position(|r| *r == s)
    .unwrap() as u64
}
fn failure(e: &TrustError) -> [u64; 5] {
    use TrustError::*;
    match e {
        Oversized { role: r, limit } => [1, role(r), *limit as u64, 0, 0],
        Malformed { role: r, .. } => [detail(e) as u64, role(r), 0, 0, 0],
        InvalidPolicy { .. } | TimestampBindingMismatch { .. } => [detail(e) as u64, 0, 0, 0, 0],
        ClockUnavailable => [45, 0, 0, 0, 0],
        ClockRollback { now, time_floor } => [46, 0, *now, *time_floor, 0],
        FutureTimestamp {
            role: r,
            issued_at,
            now,
        } => [47, role(r), *issued_at, *now, 0],
        ChainTooLong { steps, max } => [48, 0, *steps as u64, *max as u64, 0],
        VersionJump { expected, got } => [49, 0, *expected, *got, 0],
        DomainMismatch { got, .. } => [50, 0, got.len() as u64, 0, 0],
        ChannelMismatch { got, .. } => [51, 0, got.len() as u64, 0, 0],
        InsufficientSignatures {
            role: r,
            valid,
            required,
        } => [52, role(r), *valid as u64, *required as u64, 0],
        RootExpired {
            version,
            expires_at,
            now,
        } => [53, 0, *version, *expires_at, *now],
        TimestampRequired => [54, 0, 0, 0, 0],
        TimestampExpired { expires_at, now } => [55, 0, *expires_at, *now, 0],
        TimestampRollback { seq, floor } => [56, 0, *seq, *floor, 0],
        TargetsExpired { expires_at, now } => [57, 0, *expires_at, *now, 0],
        TargetsRollback { seq, floor } => [58, 0, *seq, *floor, 0],
        ImmutableConflict { seq } => [59, 0, *seq, 0, 0],
        ValidityExceedsPolicy { role: r, span, max } => [60, role(r), *span, *max, 0],
        WorkBoundExceeded { checks, max } => [61, 0, *checks as u64, *max as u64, 0],
    }
}
fn emit(
    data: Vec<u8>,
    trace: Trace,
    state: Option<&TrustState>,
    rotated: bool,
    counts: VerificationCounts,
    warn: usize,
    error: Option<&TrustError>,
) {
    let mut r = [0u64; 17];
    let mut bytes = vec![];
    if let Some(e) = error {
        r[..5].copy_from_slice(&failure(e));
    }
    if let Some(s) = state {
        r[5..12].copy_from_slice(&[
            rotated as u64,
            s.root_version,
            s.timestamp_seq_floor,
            s.targets_seq_floor,
            s.time_floor,
            s.timestamp_sha256.is_some() as u64,
            s.timestamp_floor_keys
                .as_ref()
                .map_or(u64::MAX, |v| v.len() as u64),
        ]);
        bytes = pins(s);
        if data[280] != 2 {
            r[16] = s.root_bytes.len() as u64;
            bytes.resize(192, 0);
            bytes.extend(&s.root_bytes);
        }
        if let Some(ids) = &s.timestamp_floor_keys {
            if !ids.is_empty() && ids.len() <= 32 {
                bytes.resize(8384, 0);
                for id in ids {
                    label(&mut bytes, id);
                }
            }
        }
    }
    if let Some(TrustError::DomainMismatch { got, .. } | TrustError::ChannelMismatch { got, .. }) =
        error
    {
        bytes.resize(bytes.len().max(64 + got.len()), 0);
        bytes[64..64 + got.len()].copy_from_slice(got.as_bytes())
    }
    r[12..16].copy_from_slice(&[
        counts.root_steps as u64,
        counts.root_sig_checks as u64,
        counts.total_sig_checks as u64,
        warn as u64,
    ]);
    let mut answer: Vec<_> = r.into_iter().flat_map(u64::to_le_bytes).collect();
    answer.extend(bytes);
    println!(
        "verify {} {} {}",
        hex(&data),
        hex(&answer),
        trace
            .0
            .into_inner()
            .iter()
            .map(|v| hex(v))
            .collect::<Vec<_>>()
            .join(",")
    );
}
fn outcome(d: Vec<u8>, t: Trace, x: &VerifiedOutcome) {
    assert_eq!(x.next_state.targets_sha256, x.targets_sha256);
    for w in &x.warnings {
        assert_eq!(*w, "signed-head validity exceeds 30-day default window");
    }
    emit(
        d,
        t,
        Some(&x.next_state),
        false,
        x.counts,
        x.warnings.len(),
        None,
    )
}
fn refused(d: Vec<u8>, t: Trace, e: &UpdateError) {
    emit(
        d,
        t,
        e.rotated_root.as_deref(),
        e.rotated_root.is_some(),
        Default::default(),
        0,
        Some(&e.error),
    )
}
fn record_update(
    s: &TrustState,
    n: Option<u64>,
    c: &[&[u8]],
    ts: Option<&[u8]>,
    g: &[u8],
    _: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<VerifiedOutcome, UpdateError> {
    let d = packet(3, s, n, c, ts, g, p, Default::default());
    let t = Trace::default();
    let r = exact_trust::verify_update(s, n, c, ts, g, &t, p);
    match &r {
        Ok(x) => outcome(d, t, x),
        Err(e) => refused(d, t, e),
    }
    r
}
fn record_chain(
    s: &TrustState,
    n: Option<u64>,
    c: &[&[u8]],
    _: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<VerifiedRoot, UpdateError> {
    let d = packet(1, s, n, c, None, &[], p, Default::default());
    let t = Trace::default();
    let r = exact_trust::verify_root_chain(s, n, c, &t, p);
    match &r {
        Ok(x) => emit(d, t, Some(&x.next_state), x.rotated, x.counts, 0, None),
        Err(e) => refused(d, t, e),
    }
    r
}
fn record_release(
    root: &VerifiedRoot,
    n: Option<u64>,
    ts: Option<&[u8]>,
    g: &[u8],
    _: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<VerifiedOutcome, TrustError> {
    let d = release_packet(root, n, ts, g, p);
    let t = Trace::default();
    let r = exact_trust::verify_release(root, n, ts, g, &t, p);
    match &r {
        Ok(x) => outcome(d, t, x),
        Err(e) => emit(d, t, None, false, Default::default(), 0, Some(e)),
    }
    r
}
fn extra() {
    let (a, b, t) = (kp(23), kp(24), kp(27));
    let policy = VerifierPolicy::default();
    let root = make_root(
        1,
        100,
        2000,
        FreshnessPolicy::SignedHead { max_age_secs: 300 },
        &[&a, &b],
        &[&t],
        &[],
        &[&a, &b],
    );
    let state = initial_state(root, 100);
    for n in [None, Some(100), Some(2000)] {
        let d = packet(0, &state, n, &[], None, &[], policy, Default::default());
        let trace = Trace::default();
        let r = exact_trust::verify_root_self_signature(&state.root_bytes, n, &trace, policy);
        emit(
            d,
            trace,
            None,
            false,
            Default::default(),
            0,
            r.as_ref().err(),
        );
    }
    let _ = record_chain(
        &state,
        Some(101),
        &[b"".as_slice(); 17],
        &RingEd25519Verifier,
        policy,
    );
    let mut seed = 70921u32;
    let good = make_targets(1, 100, 400, "a", &[&t]);
    for idx in 0..10 {
        let mut s = state.clone();
        let mut bytes = good.clone();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % bytes.len();
        match idx {
            0 => s.domain = "other".into(),
            1 => s.channel = "other".into(),
            2 => s.root_version = 2,
            3 => {}
            _ => bytes[j] ^= 1,
        }
        let _ = record_update(
            &s,
            Some(101),
            &[],
            None,
            &bytes,
            &RingEd25519Verifier,
            policy,
        );
    }
    for url in [
        "http://[::1]:80",
        "http://127.0.0.1",
        "https://a.:65535/%2f",
        "https://a:65536",
        "https://[1:2:3:4:5:6::8]",
        "http://localhost",
        "https://a/%",
        "https://-z/",
        "https://a/@",
        "https://a/#",
        "https://[::ffff:192.0.2.1]",
    ] {
        for allow in [false, true] {
            println!(
                "origin {} {} {}",
                allow as u8,
                valid_origin_url(url, allow) as u8,
                hex(url.as_bytes())
            );
        }
    }
    for i in 0..20 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let url = format!("https://a{seed}.host:{}/%{:x}", seed % 80000, seed % 257);
        println!(
            "origin 0 {} {}",
            valid_origin_url(&url, false) as u8,
            hex(url.as_bytes())
        );
        let raw = vec![seed as u8; i * 7];
        println!("hash {} {}", sha256_hex(&raw), hex(&raw));
    }
}

// Shadow helper calls only in the explorer module. The unmodified
// reference functions below still produce the payload and the answer.
fn encode_envelope(payload: &str, signatures: &[SignatureEntry]) -> String {
    let text = exact_trust::encode_envelope(payload, signatures);
    let data = text.as_bytes();
    let (role, err) = if payload.starts_with("exact-trust-v1:root") {
        (1, exact_trust::parse_root(data).err())
    } else if payload.starts_with("exact-trust-v1:targets") {
        (2, exact_trust::parse_targets(data).err())
    } else {
        (3, exact_trust::parse_timestamp(data).err())
    };
    println!(
        "doc {role} {} {}",
        err.as_ref().map_or(0, detail),
        hex(data)
    );
    text
}
fn key_id(key: &[u8; 32]) -> String {
    let value = exact_trust::key_id(key);
    println!("id {value} {}", hex(key));
    value
}
fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let value = exact_trust::sha256_bytes(data);
    println!("hash {} {}", hex(&value), hex(data));
    value
}

fn security_edges() {
    let v = RingEd25519Verifier;
    for line in std::fs::read_to_string("edges.txt").unwrap().lines() {
        let mut fields = line.split(' ');
        let name = fields.next().unwrap();
        let key = unhex(fields.next().unwrap());
        let sig = unhex(fields.next().unwrap());
        let msg = unhex(fields.next().unwrap());
        let ok = ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &key)
            .verify(&msg, &sig)
            .is_ok();
        if name.starts_with("rfc") || matches!(name, "t4" | "k:fit_valid" | "k:s_bit" | "k:s_low_bits") {
            assert!(ok, "{name}");
        }
        if matches!(name, "k:fit_r_bit" | "k:s_high_bit") {
            assert!(!ok, "{name}");
        }
        if name == "t1" || name == "t2" {
            assert!(!ok);
        }
        if name.starts_with("rfc") || name.starts_with("k:") || matches!(name, "t1" | "t2" | "t4" | "scalar") {
            println!("ed {} {}{}{}", ok as u8, hex(&key), hex(&sig), hex(&msg));
        }
    }
    let (a, b) = (kp(31), kp(32));
    let root = make_root(
        1,
        100,
        2000,
        FreshnessPolicy::SignedHead { max_age_secs: 300 },
        &[&a, &b],
        &[&a],
        &[],
        &[&a, &b],
    );
    let mut meta = exact_trust::parse_root(&root).unwrap().1;
    for n in [128, 129] {
        meta.domain = "a".repeat(n);
        let doc = sign_payload(&serialize_root(&meta), &[&a, &b]);
        assert_eq!(record_root(&doc).is_ok(), n == 128);
    }
    meta.domain = "exact.toolchain".into();
    // Two distinct signatures that ring accepts for one public key.
    let mut identity = [0; 32];
    identity[0] = 1;
    let id = key_id(&identity);
    meta.targets.keys.push(PublicKeyEntry {
        key_id: id.clone(),
        public_key: identity,
    });
    meta.targets.keys.sort_by_key(|k| k.key_id.clone());
    meta.targets.threshold = 2;
    let s = initial_state(sign_payload(&serialize_root(&meta), &[&a, &b]), 100);
    let g = make_targets(1, 100, 400, "a", &[&a]);
    let payload = exact_trust::parse_targets(&g).unwrap().0.payload;
    let mut first = [0; 64];
    first[0] = 1;
    let mut second = [0; 64];
    second[..32].fill(0x66);
    second[0] = 0x58;
    second[32] = 1;
    for sig in [first, second] {
        assert!(v.verify(&identity, payload.as_bytes(), &sig));
    }
    let tg = encode_envelope(
        payload,
        &[first, second].map(|signature| SignatureEntry {
            key_id: id.clone(),
            signature,
        }),
    );
    let e = record_update(
        &s,
        Some(101),
        &[],
        None,
        tg.as_bytes(),
        &v,
        VerifierPolicy::default(),
    )
    .unwrap_err();
    assert!(matches!(
        e.error,
        TrustError::InsufficientSignatures {
            valid: 1,
            required: 2,
            ..
        }
    ));
}

// Each bound of the origin and parser rules with an input on each side of it,
// recorded with Rust's answer for the K replay (vectors after `case bounds`).
fn bounds() {
    let label = |c: char, n: usize| c.to_string().repeat(n);
    let host253 = [label('a', 63), label('b', 63), label('c', 63), label('d', 61)].join(".");
    let host254 = [label('a', 63), label('b', 63), label('c', 63), label('d', 62)].join(".");
    let mut urls = vec![
        format!("https://{host253}"),
        format!("https://{host254}"),
        format!("https://{host253}."),
        format!("https://{host254}."),
        format!("https://{host253}:443/x"),
        format!("https://{host254}:443/x"),
        format!("https://{}", label('a', 63)),
        format!("https://{}", label('a', 64)),
        format!("https://x.{}.y", label('7', 63)),
        format!("https://x.{}.y", label('7', 64)),
        format!("https://{}-", label('a', 62)),
    ];
    for s in [
        "https://[1:2:3:4:5:6:7:abcd]",
        "https://[1:2:3:4:5:6:7:abcde]",
        "https://[1:2:3:4:5:6:7:0abc]",
        "https://[1:2:3:4:5:6:7:00abc]",
        "https://[abcd::]",
        "https://[abcde::]",
        "https://[::1.2.3.255]",
        "https://[::1.2.3.256]",
        "https://[::255.2.3.4]",
        "https://[::256.2.3.4]",
        "https://[::1.2.3.2550]",
        "https://[::1.2.3.0]",
        "https://[::1.2.3.00]",
        "https://[::1.2.3.04]",
        "https://[::1.2.3.40]",
        "https://[::01.2.3.4]",
        "https://[::10.2.3.4]",
        "https://[::0.0.0.0]",
        "https://[::1.2.3]",
        "https://[::1.2.3.4.5]",
        "https://[::1.2..4]",
        "https://[::1.2.3.]",
        "https://[1:2:3:4:5:6:7:8]",
        "https://[1:2:3:4:5:6:7]",
        "https://[1:2:3:4:5:6:7:8:9]",
        "https://[1:2:3:4:5:6:7::]",
        "https://[1:2:3:4:5:6:7:8::]",
        "https://[::2:3:4:5:6:7:8]",
        "https://[::1:2:3:4:5:6:7:8]",
        "https://[1:2:3::5:6:7:8]",
        "https://[1:2:3:4:5:6:1.2.3.4]",
        "https://[1:2:3:4:5:1.2.3.4]",
        "https://[1:2:3:4:5:6:7:1.2.3.4]",
        "https://[1:2:3:4:5::1.2.3.4]",
        "https://[1:2:3:4:5:6::1.2.3.4]",
        "https://[::]",
        "https://[:]",
        "https://[:::]",
        "https://[1::2::3]",
        "https://[1:]",
        "https://[:1]",
        "https://[1::]",
        "https://[]",
        "https://[1:2:3:4:5:6:7:8]:443",
        "https://a:65535",
        "https://a:65536",
        "https://a:99999",
        "https://a:0",
        "https://a:00",
        "https://a:1",
        "https://a:01",
        "https://a:",
        "https://a:+1",
        "https://:443",
        "https://1.2.3.256",
        "https://1.2.3.4",
        "https://a.-b",
        "https://a-.b",
        "https://a.b-",
        "https://-a",
        "https://a--b",
        "https://.",
        "https://a..b",
        "https://.a",
        "https://a.",
        "https://a./",
        "https://A-Z.09",
        "https://a_b",
        "https://a/%41%4a%4F",
        "https://a/%4",
        "https://a/%g1",
        "https://a/%",
        "https://a/~!$&'()*+,;=:@-._",
        "https://a/\"",
        "https://a/[",
        "http://127.0.0.1:8080/x",
        "http://127.0.0.2",
        "http://[::1]",
        "http://[::2]",
        "http://localhost",
        "httpx://a",
        "https:/a",
        "https//a",
        "ftp://a",
        "HTTPS://a",
    ] {
        urls.push(s.to_string());
    }
    for url in &urls {
        for allow in [false, true] {
            println!("origin {} {} {}", allow as u8, valid_origin_url(url, allow) as u8, hex(url.as_bytes()));
        }
    }
    let parse = |s: &[u8]| {
        let r = exact_trust::parse_root(s);
        println!("parse 1 {} {}", r.as_ref().err().map_or(0, detail), hex(s));
    };
    let keys: Vec<Ed25519KeyPair> = (1..=18).map(kp).collect();
    let all: Vec<&Ed25519KeyPair> = keys.iter().collect();
    let (a, b) = (all[0], all[1]);
    let root = |signers: &[&Ed25519KeyPair]| {
        make_root(1, 100, 2000, FreshnessPolicy::SignedHead { max_age_secs: 300 }, &[a, b], &[a], &[], signers)
    };
    // The cap on signature entries: 16 parse and 17 do not.
    for n in [1, 15, 16, 17, 18] {
        parse(&root(&all[..n]));
    }
    // The last digit of a u64 and the values beside the largest.
    let doc = String::from_utf8(root(&[a, b])).unwrap();
    assert_eq!(doc.matches("expires_at 2000\n").count(), 1);
    for value in [
        "18446744073709551615",
        "18446744073709551616",
        "18446744073709551619",
        "18446744073709551620",
        "18446744073709551609",
        "18446744073709551610",
        "1844674407370955161",
        "184467440737095516150",
        "99999999999999999999",
        "018446744073709551615",
        "0000000000000000000002000",
        "+2000",
        "-0",
        "2000 ",
        "",
        "0x7d0",
    ] {
        parse(doc.replace("expires_at 2000\n", &format!("expires_at {value}\n")).as_bytes());
    }
}

// Inputs for the origin survivors of kmutate: a character on each side of the
// digit, letter and hex ranges, a dot or colon where a group ends, an empty
// last label, brackets on one side only and the shortest schemes.
fn bounds2() {
    for url in [
        "", "h", "http:", "http:/", "http://", "https:/", "https://", "https://a",
        "https://a/%/1", "https://a/%1/", "https://a/%:0", "https://a/%0:", "https://a/%@0", "https://a/%`0",
        "https://a/%G0", "https://a/%0g", "https://a/%fF", "https://a/%[0", "https://a/%{0", "https://a/b@c",
        "https://u@a", "https://a@", "https://a`b", "https://a@b.c", "https://a{b", "https://a[b",
        "https://a/b", "https://A", "https://Z9", "https://z0", "https://a:b", "https://a`", "https://a{",
        "https://[::1a2.3.4]", "https://[::12.3.4.5]", "https://[::1.2.3.4x]", "https://[::1.2x3.4]",
        "https://[::1:2.3.4]", "https://[::1.2:3.4]", "https://[1x::]", "https://[::1x2]", "https://[1g2::]",
        "https://[::g]", "https://[::@]", "https://[::`]", "https://[::/]", "https://[:::1]",
        "https://[::1:]", "https://[1::2:]", "https://[1:2:3:4:5:6:7:]", "https://[1:2:3:4:5:6:7:8:]",
        "https://a..", "https://a../x", "https://a.b..", "https://..", "https://a.b.",
        "https://1::]", "https://x::1]", "https://[::1", "https://::1]", "https://a]", "https://[a",
        "https://[::1]x", "https://[::1]:x", "https://[::1]:443", "https://[::1]:0", "https://[a]",
        "http://127.0.0.1:0", "http://127.0.0.1:65536", "http://[::1]:80", "http://127.0.0.1.",
    ] {
        for allow in [false, true] {
            println!("origin {} {} {}", allow as u8, valid_origin_url(url, allow) as u8, hex(url.as_bytes()));
        }
    }
    // Each role's size limit, and the caps a root's numbers and key lists meet.
    let parse = |role: u32, s: &[u8]| {
        let e = match role {
            1 => exact_trust::parse_root(s).err(),
            2 => exact_trust::parse_targets(s).err(),
            _ => exact_trust::parse_timestamp(s).err(),
        };
        println!("parse {role} {} {}", e.as_ref().map_or(0, detail), hex(s));
    };
    for (role, limit) in [(1u32, ROOT_LIMIT), (2, TARGETS_LIMIT), (3, TIMESTAMP_LIMIT)] {
        for n in [limit - 1, limit, limit + 1] {
            parse(role, &vec![b'a'; n]);
        }
    }
    let keys: Vec<Ed25519KeyPair> = (40..=49).map(kp).collect();
    let all: Vec<&Ed25519KeyPair> = keys.iter().collect();
    let policy = |age| FreshnessPolicy::SignedHead { max_age_secs: age };
    for n in [8, 9] {
        parse(1, &make_root(1, 100, 2000, policy(300), &all[..n], &all[..1], &[], &all[..2]));
        parse(1, &make_root(1, 100, 2000, policy(300), &all[..2], &all[..n], &all[..n], &all[..2]));
    }
    for age in [86_399, 86_400, 86_401] {
        let root = make_root(1, 100, 2000, FreshnessPolicy::Automated { max_age_secs: age }, &all[..2], &all[..1], &all[..1], &all[..2]);
        parse(1, &root);
    }
    for age in [MAX_SIGNED_HEAD_AGE - 1, MAX_SIGNED_HEAD_AGE, MAX_SIGNED_HEAD_AGE + 1] {
        parse(1, &make_root(1, 100, 2000, policy(age), &all[..2], &all[..1], &[], &all[..2]));
        let mut meta = exact_trust::parse_root(&make_root(1, 100, 2000, policy(300), &all[..2], &all[..1], &[], &all[..2])).unwrap().1;
        meta.max_targets_validity = age;
        parse(1, &sign_payload(&serialize_root(&meta), &all[..2]));
    }
    // Targets with each optional hash alone and with neither.
    let mut meta = exact_trust::parse_targets(&make_targets(1, 100, 400, "a", &all[..1])).unwrap().1;
    for (core, qual) in [(true, false), (false, true), (false, false)] {
        meta.core_sha256 = core.then(|| sha256_bytes(b"core"));
        meta.qualification_sha256 = qual.then(|| sha256_bytes(b"qual"));
        parse(2, &sign_payload(&serialize_targets(&meta), &all[..1]));
    }
}

// Generated documents for the K replay: valid roots, targets and timestamps
// with one to three edits of their lines, values, keys, bytes or signature
// section. Rust's answer selects what is kept: up to three per role, refusal
// and first edited line, two accepted, so each refusal is replayed from every
// line the edits reach it from.
fn bounds3() {
    let mut seed = 0x5eed_2026_1215u64;
    let mut next = move |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as usize) % n.max(1)
    };
    let keys: Vec<Ed25519KeyPair> = (60..=69).map(kp).collect();
    let k: Vec<&Ed25519KeyPair> = keys.iter().collect();
    let hex64 = |c: char| c.to_string().repeat(64);
    let tokens: Vec<String> = [
        "", "0", "1", "00", "01", "2", "3", "8", "9", "255", "256", "18446744073709551615",
        "18446744073709551616", "-1", "+1", " 1", "1 ", "a", "A", "x:y", "x y", "\u{e9}", "-a", "a-", "a..b",
        "automated:300", "automated:0", "automated:86400", "automated:86401", "automated:", "automated",
        "signed-head:1", "signed-head:7776000", "signed-head:7776001", "signed-head:", "none:1",
        "stable", "exact.toolchain", "aarch64-apple-darwin",
    ]
    .iter()
    .map(|s| s.to_string())
    .chain([hex64('a'), hex64('A'), "a".repeat(63), "a".repeat(65), "0".repeat(64), "g".repeat(64)])
    .collect();
    let mut bases: Vec<(u32, Vec<u8>)> = Vec::new();
    for (age, n) in [(300, 1), (86_400, 2), (1, 3)] {
        let policy = if n == 2 { FreshnessPolicy::Automated { max_age_secs: age } } else { FreshnessPolicy::SignedHead { max_age_secs: age } };
        bases.push((1, make_root(n as u64, 100, 2000, policy, &k[..n + 1], &k[..n], &k[2..2 + n], &k[..n + 1])));
    }
    bases.push((1, make_root(1, 100, 2000, FreshnessPolicy::SignedHead { max_age_secs: 300 }, &k[..2], &k[..1], &[], &k[..2])));
    let targets = make_targets(7, 100, 400, "abc123", &k[..2]);
    bases.push((2, targets.clone()));
    let mut meta = exact_trust::parse_targets(&targets).unwrap().1;
    meta.core_sha256 = None;
    bases.push((2, sign_payload(&serialize_targets(&meta), &k[..1])));
    bases.push((3, make_timestamp(3, 100, 200, 7, &targets, &k[..1])));
    bases.push((3, make_timestamp(u64::MAX, 0, u64::MAX, 0, b"", &k[..3])));
    let mut kept: std::collections::BTreeMap<(u32, u32, usize), usize> = Default::default();
    for _ in 0..60_000 {
        let (role, base) = &bases[next(bases.len())];
        let text = String::from_utf8(base.clone()).unwrap();
        let (payload, sigs) = text.split_once("\n---\n").unwrap();
        let mut lines: Vec<String> = payload.split('\n').map(String::from).collect();
        let mut tail: Vec<String> = sigs.split('\n').map(String::from).collect();
        let mut first = usize::MAX;
        for _ in 0..1 + next(3) {
            let in_tail = next(5) == 0;
            let section = if in_tail { &mut tail } else { &mut lines };
            let i = next(section.len());
            if first == usize::MAX {
                first = if in_tail { 100 } else { i };
            }
            match next(8) {
                0 => {
                    let v = tokens[next(tokens.len())].clone();
                    let key = section[i].split_once(' ').map_or(section[i].clone(), |(a, _)| a.to_string());
                    section[i] = format!("{key} {v}");
                }
                1 => {
                    section.remove(i);
                }
                2 => {
                    let line = section[i].clone();
                    section.insert(i, line);
                }
                3 if i + 1 < section.len() => section.swap(i, i + 1),
                4 => {
                    let rest = section[i].split_once(' ').map_or(String::new(), |(_, b)| b.to_string());
                    let names = ["domain", "channel", "version", "root_keys", "targets_keys", "timestamp_keys", "sig", "critical_x", "x", "sequence", "commit", "target"];
                    section[i] = format!("{} {rest}", names[next(names.len())]);
                }
                5 => section.insert(i, ["unknown 1", "critical_x 1", "", " ", "sig", "---"][next(6)].to_string()),
                6 => {
                    let mut b = section[i].clone().into_bytes();
                    if !b.is_empty() {
                        let j = next(b.len());
                        b[j] = [b'0', b'g', b'A', b':', b'-', b' ', b'\t', b'f', b'9', b'.'][next(10)];
                    }
                    section[i] = String::from_utf8_lossy(&b).into_owned();
                }
                _ => {
                    let cut = next(section[i].len() + 1);
                    section[i] = section[i].chars().take(cut).collect();
                }
            }
        }
        let mut doc = format!("{}\n---\n{}", lines.join("\n"), tail.join("\n")).into_bytes();
        if next(20) == 0 {
            let j = next(doc.len());
            doc[j] = [0u8, 0x0d, 0xff, b'\n'][next(4)];
        }
        let e = match role {
            1 => exact_trust::parse_root(&doc).err(),
            2 => exact_trust::parse_targets(&doc).err(),
            _ => exact_trust::parse_timestamp(&doc).err(),
        };
        let code = e.as_ref().map_or(0, detail);
        let seen = kept.entry((*role, code, first)).or_default();
        if *seen < if code == 0 { 2 } else { 3 } {
            *seen += 1;
            println!("parse {role} {code} {}", hex(&doc));
        }
    }
}

// Verifier bounds: a chain of exactly the most root steps, and signed-head
// targets valid for exactly the 30-day default window and one second more.
fn bounds4() {
    let (a, b, t) = (kp(71), kp(72), kp(73));
    let policy = VerifierPolicy::default();
    let root = make_root(1, 100, 9_000_000, FreshnessPolicy::SignedHead { max_age_secs: MAX_SIGNED_HEAD_AGE }, &[&a, &b], &[&t], &[], &[&a, &b]);
    let state = initial_state(root, 100);
    let _ = record_chain(&state, Some(101), &[b"".as_slice(); 16], &RingEd25519Verifier, policy);
    for span in [DEFAULT_SIGNED_HEAD_MAX_AGE, DEFAULT_SIGNED_HEAD_MAX_AGE + 1] {
        let tg = make_targets(1, 100, 100 + span, "a", &[&t]);
        let r = record_update(&state, Some(101), &[], None, &tg, &RingEd25519Verifier, policy);
        assert!(r.is_ok(), "{r:?}");
    }
}

// Documents the generator does not reach: payloads that end in a line feed,
// key IDs that share leading bytes (in order and swapped), a key ID wrong in
// its last byte, every identifier character, an empty optional hash and a
// key list that ends exactly at the payload's end.
fn bounds5() {
    let parse = |role: u32, s: &[u8]| {
        let e = match role {
            1 => exact_trust::parse_root(s).err(),
            2 => exact_trust::parse_targets(s).err(),
            _ => exact_trust::parse_timestamp(s).err(),
        };
        println!("parse {role} {} {}", e.as_ref().map_or(0, detail), hex(s));
    };
    let split = |doc: &[u8]| {
        let text = String::from_utf8(doc.to_vec()).unwrap();
        let (a, b) = text.split_once("\n---\n").unwrap();
        (a.to_string(), b.to_string())
    };
    let join = |payload: &str, sigs: &str| format!("{payload}\n---\n{sigs}").into_bytes();
    let (a, b, t) = (kp(81), kp(82), kp(83));
    let root = make_root(1, 100, 2000, FreshnessPolicy::SignedHead { max_age_secs: 300 }, &[&a, &b], &[&t], &[&t], &[&a, &b]);
    let targets = make_targets(1, 100, 400, "a", &[&t]);
    let stamp = make_timestamp(1, 100, 200, 1, &targets, &[&t]);
    for (role, doc) in [(1, &root), (2, &targets), (3, &stamp)] {
        let (payload, sigs) = split(doc);
        parse(role, &join(&format!("{payload}\n"), &sigs));
        parse(role, &join(&format!("{payload}\n\n"), &sigs));
        for (name, value) in [("domain", "a_b"), ("domain", "a/b"), ("domain", "a:b"), ("domain", "a-b.c"), ("domain", "a^b"),
            ("domain", "a`b"), ("domain", "a.b"), ("channel", "x_y/z"), ("channel", "x0"), ("domain", "a,b")] {
            let text = payload.replacen(&format!("\n{name} "), &format!("\n{name} {value}"), 1);
            let line_end = text.find(&format!("\n{name} {value}")).unwrap() + name.len() + value.len() + 2;
            let rest = &text[line_end..];
            let after = rest.find('\n').map_or(String::new(), |i| rest[i..].to_string());
            parse(role, &join(&format!("{}{}", &text[..line_end], after), &sigs));
        }
    }
    let (payload, sigs) = split(&targets);
    for (name, value) in [("target", "x86_64/linux:gnu"), ("commit", "a_b"), ("core_sha256", ""), ("qualification_sha256", "")] {
        let at = payload.find(&format!("\n{name} ")).unwrap() + name.len() + 2;
        let end = payload[at..].find('\n').map_or(payload.len(), |i| at + i);
        parse(2, &join(&format!("{}{value}{}", &payload[..at], &payload[end..]), &sigs));
    }
    // The timestamp key list of a signed-head root: one key named, none listed.
    let (payload, sigs) = split(&root);
    let cut = payload.find("\ntimestamp_keys 1\n").unwrap() + "\ntimestamp_keys 1\n".len();
    parse(1, &join(&payload[..cut], &sigs));
    parse(1, &join(&payload[..cut - 1], &sigs));
    // Key IDs equal in their first byte and in their first two.
    let mut found = Vec::new();
    let ids: Vec<(u8, String)> = (0..=255u8).map(|seed| { let k = kp(seed); let key: [u8; 32] = k.public_key().as_ref().try_into().unwrap(); (seed, exact_trust::key_id(&key)) }).collect();
    for (prefix, most) in [(2, 8), (4, 1)] {
        let mut taken = 0;
        'outer: for (i, (x, a)) in ids.iter().enumerate() {
            for (y, b) in &ids[i + 1..] {
                if a[..prefix] == b[..prefix] && !found.iter().any(|(p, q)| [p, q].contains(&x) || [p, q].contains(&y)) {
                    found.push((*x, *y));
                    taken += 1;
                    if taken == most {
                        break 'outer;
                    }
                }
            }
        }
    }
    // Two-byte shared prefixes need more keys than one-byte seeds give.
    let wide = |i: u32| {
        let mut seed = [7u8; 32];
        seed[..4].copy_from_slice(&i.to_le_bytes());
        Ed25519KeyPair::from_seed_unchecked(&seed).unwrap()
    };
    let raw = |k: &Ed25519KeyPair| -> [u8; 32] { k.public_key().as_ref().try_into().unwrap() };
    let wide_ids: Vec<(u32, String)> = (0..4000).map(|i| (i, exact_trust::key_id(&raw(&wide(i))))).collect();
    let mut pairs = Vec::new();
    'wide: for (i, (x, a)) in wide_ids.iter().enumerate() {
        for (y, b) in &wide_ids[i + 1..] {
            if a[..4] == b[..4] {
                pairs.push((wide(*x), wide(*y)));
                if pairs.len() == 4 {
                    break 'wide;
                }
            }
        }
    }
    let narrow: Vec<(Ed25519KeyPair, Ed25519KeyPair)> = found.into_iter().map(|(x, y)| (kp(x), kp(y))).collect();
    for (p, q) in narrow.iter().chain(&pairs) {
        let doc = make_root(1, 100, 2000, FreshnessPolicy::SignedHead { max_age_secs: 300 }, &[&p, &q], &[&t], &[], &[&p, &q]);
        parse(1, &doc);
        let (payload, sigs) = split(&doc);
        let mut lines: Vec<&str> = payload.split('\n').collect();
        let at = lines.iter().position(|l| l.starts_with("root_keys ")).unwrap();
        lines.swap(at + 1, at + 2);
        parse(1, &join(&lines.join("\n"), &sigs));
    }
    // A key ID that differs from sha256(key) in its last hex digit only.
    let (payload, sigs) = split(&root);
    let mut lines: Vec<String> = payload.split('\n').map(String::from).collect();
    let at = lines.iter().position(|l| l.starts_with("targets_keys ")).unwrap() + 1;
    let mut id = lines[at].clone().into_bytes();
    id[63] = if id[63] == b'0' { b'1' } else { b'0' };
    lines[at] = String::from_utf8(id).unwrap();
    parse(1, &join(&lines.join("\n"), &sigs));
}

// Documents refused while parsing inside verification, where the reply
// carries the role and limit: each role over its size limit, malformed,
// and each policy refusal of a next root and of the current root.
fn bounds6() {
    let (a, b, t, s) = (kp(81), kp(82), kp(83), kp(84));
    let policy = VerifierPolicy::default();
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let root = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s], &[&a, &b]);
    let state = initial_state(root.clone(), 100);
    let base = exact_trust::parse_root(&root).unwrap().1;
    let mut bad: Vec<Vec<u8>> = vec![vec![b'a'; ROOT_LIMIT + 1], b"a".to_vec()];
    for edit in 0..6 {
        let mut meta = base.clone();
        meta.version = 2;
        match edit {
            0 => meta.root.threshold = 0,
            1 => meta.targets.threshold = 2,
            2 => {
                meta.timestamp.keys.clear();
                meta.timestamp.threshold = 1;
            }
            3 => meta.freshness = FreshnessPolicy::Automated { max_age_secs: 86_401 },
            4 => meta.freshness = FreshnessPolicy::SignedHead { max_age_secs: MAX_SIGNED_HEAD_AGE + 1 },
            _ => meta.max_targets_validity = MAX_SIGNED_HEAD_AGE + 1,
        }
        bad.push(sign_payload(&serialize_root(&meta), &[&a, &b]));
    }
    for doc in &bad {
        let r = record_chain(&state, Some(101), &[doc.as_slice()], &RingEd25519Verifier, policy);
        assert!(r.is_err());
        let mut current = state.clone();
        current.root_bytes = doc.clone();
        let r = record_update(&current, Some(101), &[], None, b"", &RingEd25519Verifier, policy);
        assert!(r.is_err());
    }
    let tg = make_targets(1, 100, 400, "a", &[&t]);
    let ts = make_timestamp(1, 100, 200, 1, &tg, &[&s]);
    // A timestamp is read only under automated freshness.
    let auto = FreshnessPolicy::Automated { max_age_secs: 300 };
    let automated = initial_state(make_root(1, 100, 2000, auto, &[&a, &b], &[&t], &[&s], &[&a, &b]), 100);
    for (st, stamp, targets) in [
        (&state, ts.clone(), vec![b'a'; TARGETS_LIMIT + 1]),
        (&state, ts.clone(), b"a".to_vec()),
        (&automated, vec![b'a'; TIMESTAMP_LIMIT + 1], tg.clone()),
        (&automated, b"a".to_vec(), tg.clone()),
    ] {
        let r = record_update(st, Some(101), &[], Some(&stamp), &targets, &RingEd25519Verifier, policy);
        assert!(r.is_err());
    }
}

// Signature queues: a repeated (key, signature) pair, keys holding
// different numbers of signatures, and caller-built roles (stage two) that
// list one key twice, two key IDs that differ only in their last byte, and
// sixteen keys with one signature each.
fn bounds7() {
    let (a, b) = (kp(91), kp(92));
    let tk: Vec<Ed25519KeyPair> = (100..117).map(kp).collect();
    let policy = VerifierPolicy::default();
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let entry = |k: &Ed25519KeyPair| {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(k.public_key().as_ref());
        PublicKeyEntry { key_id: exact_trust::key_id(&raw), public_key: raw }
    };
    let text = String::from_utf8(make_targets(1, 100, 400, "q", &[&tk[0]])).unwrap();
    let payload = text.split_once("\n---\n").unwrap().0.to_string();
    let sig = |k: &Ed25519KeyPair, flip: u8| {
        let mut s = [0u8; 64];
        s.copy_from_slice(k.sign(payload.as_bytes()).as_ref());
        s[0] ^= flip;
        SignatureEntry { key_id: entry(k).key_id, signature: s }
    };
    let root = make_root(1, 100, 2000, head, &[&a, &b], &[&tk[0], &tk[1]], &[], &[&a, &b]);
    let state = initial_state(root, 100);
    for sigs in [
        vec![sig(&tk[0], 1), sig(&tk[0], 1)],
        vec![sig(&tk[0], 1), sig(&tk[0], 2), sig(&tk[1], 1)],
        vec![sig(&tk[1], 1), sig(&tk[0], 1), sig(&tk[0], 1), sig(&tk[0], 2), sig(&tk[1], 0)],
    ] {
        let env = encode_envelope(&payload, &sigs);
        let r = record_update(&state, Some(101), &[], None, env.as_bytes(), &RingEd25519Verifier, policy);
        eprintln!("bounds7 parsed role: {:?}", r.as_ref().err().map(|e| &e.error));
    }
    let verified = record_chain(&state, Some(101), &[], &RingEd25519Verifier, policy).unwrap();
    let mut near = entry(&tk[1]);
    near.key_id = entry(&tk[0]).key_id;
    let last = near.key_id.pop().unwrap();
    near.key_id.push(if last == '0' { '1' } else { '0' });
    let near_sig = SignatureEntry { key_id: near.key_id.clone(), signature: sig(&tk[1], 1).signature };
    let all: Vec<PublicKeyEntry> = tk.iter().map(entry).collect();
    for (threshold, keys, sigs) in [
        (2, vec![entry(&tk[0]), entry(&tk[0])], vec![sig(&tk[0], 0)]),
        (1, vec![entry(&tk[0]), entry(&tk[0])], vec![sig(&tk[0], 1), sig(&tk[0], 2)]),
        (1, vec![entry(&tk[0]), near.clone()], vec![sig(&tk[0], 1), near_sig.clone()]),
        (16, all[..16].to_vec(), tk[..16].iter().map(|k| sig(k, 0)).collect::<Vec<_>>()),
        (16, all.clone(), tk[1..].iter().map(|k| sig(k, 0)).collect::<Vec<_>>()),
        (16, all.clone(), tk[1..].iter().map(|k| sig(k, (k as *const _ == &tk[16] as *const _) as u8)).collect::<Vec<_>>()),
    ] {
        let mut v = verified.clone();
        v.root.targets = RoleKeys { threshold, keys };
        let env = encode_envelope(&payload, &sigs);
        let r = record_release(&v, Some(101), None, env.as_bytes(), &RingEd25519Verifier, policy);
        eprintln!("bounds7 caller role: {:?}", r.as_ref().err());
    }
}

// Repeated pairs past the first entry, and two entries of one key that
// differ only in the last signature byte.
fn bounds8() {
    let (a, b) = (kp(93), kp(94));
    let tk: Vec<Ed25519KeyPair> = (120..122).map(kp).collect();
    let policy = VerifierPolicy::default();
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let text = String::from_utf8(make_targets(1, 100, 400, "r", &[&tk[0]])).unwrap();
    let payload = text.split_once("\n---\n").unwrap().0.to_string();
    let sig = |k: &Ed25519KeyPair, first: u8, last: u8| {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(k.public_key().as_ref());
        let mut s = [0u8; 64];
        s.copy_from_slice(k.sign(payload.as_bytes()).as_ref());
        s[0] ^= first;
        s[63] ^= last;
        SignatureEntry { key_id: exact_trust::key_id(&raw), signature: s }
    };
    let root = make_root(1, 100, 2000, head, &[&a, &b], &[&tk[0], &tk[1]], &[], &[&a, &b]);
    let state = initial_state(root, 100);
    for sigs in [
        vec![sig(&tk[1], 1, 0), sig(&tk[0], 1, 0), sig(&tk[0], 1, 0), sig(&tk[0], 1, 1)],
        vec![sig(&tk[1], 1, 0), sig(&tk[0], 1, 0), sig(&tk[1], 1, 0), sig(&tk[0], 1, 0)],
    ] {
        let env = encode_envelope(&payload, &sigs);
        let r = record_update(&state, Some(101), &[], None, env.as_bytes(), &RingEd25519Verifier, policy);
        eprintln!("bounds8: {:?}", r.as_ref().err().map(|e| &e.error));
    }
}

// Timestamp epoch lists a caller can hold: empty and duplicate labels, labels
// that are prefixes of one another, a union that reaches exactly 32 and one
// that passes it, labels long enough that the published state is larger than
// the fixed part of the reply, no list at a positive floor through a
// rotation, and a domain or channel one byte longer or shorter than the
// root's.
fn bounds9() {
    let (a, b, t) = (kp(131), kp(132), kp(133));
    let s: Vec<Ed25519KeyPair> = (134..137).map(kp).collect();
    let policy = VerifierPolicy::default();
    let auto = FreshnessPolicy::Automated { max_age_secs: 300 };
    let id = |k: &Ed25519KeyPair| {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(k.public_key().as_ref());
        exact_trust::key_id(&raw)
    };
    let root = make_root(1, 100, 2000, auto, &[&a, &b], &[&t], &[&s[0], &s[1], &s[2]], &[&a, &b]);
    let base = initial_state(root, 100);
    let tg = make_targets(1, 100, 400, "e", &[&t]);
    let ts = make_timestamp(5, 100, 200, 1, &tg, &[&s[0]]);
    let s0 = id(&s[0]);
    let many = |n: usize| (0..n).map(|i| format!("l{i:02}")).collect::<Vec<_>>();
    let lists: Vec<Vec<String>> = vec![
        vec!["".into(), "".into(), "".into(), "".into(), s0.clone(), "".into()],
        ["b", "ab", "a", "", "aa", "a\u{e9}", "ba", "b\u{e9}", "a"].iter().map(|x| x.to_string()).chain([s0.clone()]).collect(),
        many(29).into_iter().chain([s0.clone()]).collect(),
        many(30).into_iter().chain([s0.clone()]).collect(),
        ["x", "y", "z"].iter().map(|c| c.repeat(4000)).chain([s0.clone()]).collect(),
    ];
    for list in lists {
        let mut st = base.clone();
        st.timestamp_seq_floor = 3;
        st.timestamp_floor_keys = Some(list);
        let r = record_update(&st, Some(101), &[], Some(&ts), &tg, &RingEd25519Verifier, policy);
        eprintln!("bounds9 list: {:?}", r.as_ref().map(|x| x.next_state.timestamp_floor_keys.as_ref().map(|k| k.len())).map_err(|e| &e.error));
    }
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let first = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s[0]], &[&a, &b]);
    let next = make_root(2, 100, 2000, head, &[&a, &b], &[&t], &[&s[0]], &[&a, &b]);
    let mut st = initial_state(first, 100);
    st.timestamp_seq_floor = 3;
    st.timestamp_floor_keys = None;
    let r = record_chain(&st, Some(101), &[&next], &RingEd25519Verifier, policy);
    eprintln!("bounds9 rotation: {:?}", r.as_ref().map(|x| x.rotated).map_err(|e| &e.error));
    for (domain, channel) in [("exact.toolchainz", "stable"), ("exact.toolchai", "stable"), ("exact.toolchain", "stablez"), ("exact.toolchain", "stabl")] {
        let mut st = base.clone();
        st.domain = domain.into();
        st.channel = channel.into();
        let r = record_update(&st, Some(101), &[], Some(&ts), &tg, &RingEd25519Verifier, policy);
        eprintln!("bounds9 identity: {:?}", r.as_ref().err().map(|e| &e.error));
    }
}

// More epoch lists: more labels than label bytes, a short label followed in
// the request by a 200-byte one, and an unsorted list kept by a signed-head
// update whose published state ends in an empty label.
fn bounds10() {
    let (a, b, t) = (kp(141), kp(142), kp(143));
    let s: Vec<Ed25519KeyPair> = (144..147).map(kp).collect();
    let policy = VerifierPolicy::default();
    let id = |k: &Ed25519KeyPair| {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(k.public_key().as_ref());
        exact_trust::key_id(&raw)
    };
    let tg = make_targets(1, 100, 400, "f", &[&t]);
    let ts = make_timestamp(5, 100, 200, 1, &tg, &[&s[0]]);
    let auto = FreshnessPolicy::Automated { max_age_secs: 300 };
    let root = make_root(1, 100, 2000, auto, &[&a, &b], &[&t], &[&s[0], &s[1], &s[2]], &[&a, &b]);
    let s0 = id(&s[0]);
    for list in [
        std::iter::repeat(String::new()).take(64).chain([s0.clone()]).collect::<Vec<_>>(),
        vec!["ab".into(), "a".into(), "c".repeat(200), s0.clone()],
        vec!["a".into(), "c".repeat(200), "ab".into(), s0.clone()],
    ] {
        let mut st = initial_state(root.clone(), 100);
        st.timestamp_seq_floor = 3;
        st.timestamp_floor_keys = Some(list);
        let r = record_update(&st, Some(101), &[], Some(&ts), &tg, &RingEd25519Verifier, policy);
        eprintln!("bounds10 list: {:?}", r.as_ref().map(|x| x.next_state.timestamp_floor_keys.as_ref().map(|k| k.len())).map_err(|e| &e.error));
    }
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let root = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s[0]], &[&a, &b]);
    let mut st = initial_state(root, 100);
    st.timestamp_seq_floor = 3;
    st.timestamp_floor_keys = Some(vec!["x".repeat(4000), "y".repeat(4000), "z".repeat(4000), String::new()]);
    let r = record_update(&st, Some(101), &[], None, &tg, &RingEd25519Verifier, policy);
    eprintln!("bounds10 kept: {:?}", r.as_ref().map(|x| x.next_state.timestamp_floor_keys.as_ref().map(|k| k.len())).map_err(|e| &e.error));
}

// Release edges: a time floor above both issued times, a timestamp that is
// absent under an unbounded check cap, a timestamp or targets naming another
// domain, a future timestamp, each condition of the epoch reset at its
// boundary, pins that differ only in their last byte, a caller-built
// timestamp role with threshold 0, and a signed-head age above
// max_targets_validity.
fn bounds11() {
    let (a, b, t) = (kp(151), kp(152), kp(153));
    let s0 = kp(154);
    let policy = VerifierPolicy::default();
    let auto = FreshnessPolicy::Automated { max_age_secs: 300 };
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let id = |k: &Ed25519KeyPair| {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(k.public_key().as_ref());
        exact_trust::key_id(&raw)
    };
    let aroot = make_root(1, 100, 2000, auto, &[&a, &b], &[&t], &[&s0], &[&a, &b]);
    let hroot = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s0], &[&a, &b]);
    let tg = make_targets(1, 100, 400, "g", &[&t]);
    let stamp = |seq: u64, issued: u64, expires: u64, edit: &dyn Fn(&mut TimestampMetadata)| {
        let mut m = exact_trust::parse_timestamp(&make_timestamp(seq, issued, expires, 1, &tg, &[&s0])).unwrap().1;
        edit(&mut m);
        sign_payload(&serialize_timestamp(&m), &[&s0])
    };
    let ts = stamp(5, 100, 200, &|_| {});
    let run = |st: &TrustState, now: u64, ts: Option<&[u8]>, tg: &[u8], p: VerifierPolicy| {
        let r = record_update(st, Some(now), &[], ts, tg, &RingEd25519Verifier, p);
        eprintln!("bounds11: {:?}", r.as_ref().map(|x| x.next_state.time_floor).map_err(|e| &e.error));
    };
    // Time floor 150 above both issued times (100), now 160.
    for root in [&aroot, &hroot] {
        let mut st = initial_state(root.clone(), 100);
        st.time_floor = 150;
        run(&st, 160, Some(&ts), &tg, policy);
    }
    let base = initial_state(aroot.clone(), 100);
    run(&base, 101, None, &tg, VerifierPolicy { max_sig_checks_per_role: usize::MAX });
    run(&base, 101, Some(&stamp(5, 100, 200, &|m| m.domain = "other.example".into())), &tg, policy);
    run(&base, 101, Some(&stamp(5, 500, 600, &|_| {})), &tg, policy);
    let mut other = exact_trust::parse_targets(&tg).unwrap().1;
    other.channel = "beta".into();
    let other = sign_payload(&serialize_targets(&other), &[&t]);
    run(&initial_state(hroot.clone(), 100), 101, None, &other, policy);
    // The reset: floor 0 with a pin, an empty list, floor 1, one label.
    let edge = |floor: u64, pin: Option<[u8; 32]>, list: Option<Vec<String>>, seq: u64| {
        let mut st = base.clone();
        st.timestamp_seq_floor = floor;
        st.timestamp_sha256 = pin;
        st.timestamp_floor_keys = list;
        run(&st, 101, Some(&stamp(seq, 100, 200, &|_| {})), &tg, policy);
    };
    edge(0, Some([7; 32]), Some(vec!["zz".into()]), 0);
    edge(3, None, Some(vec![]), 2);
    edge(1, None, Some(vec!["zz".into()]), 0);
    edge(3, None, Some(vec!["zz".into()]), 2);
    let mut near = sha256_bytes(&ts);
    near[31] ^= 1;
    edge(5, Some(near), Some(vec![id(&s0)]), 5);
    // The timestamp's targets hash wrong in its last byte.
    let mut bound = exact_trust::parse_timestamp(&ts).unwrap().1;
    bound.targets_sha256[31] ^= 1;
    run(&base, 101, Some(&sign_payload(&serialize_timestamp(&bound), &[&s0])), &tg, policy);
    // Targets pins: only the last byte set; floor equal with another pin
    // and a different timestamp floor; floor 0 and no pin under a positive
    // timestamp floor.
    let tg0 = make_targets(0, 100, 400, "g", &[&t]);
    let pins = |floor: u64, pin: [u8; 32], ts_floor: u64, tg: &[u8]| {
        let mut st = initial_state(hroot.clone(), 100);
        st.targets_seq_floor = floor;
        st.targets_sha256 = pin;
        st.timestamp_seq_floor = ts_floor;
        run(&st, 101, None, tg, policy);
    };
    let mut last = [0u8; 32];
    last[31] = 1;
    pins(0, last, 0, &tg0);
    pins(1, [9; 32], 3, &tg);
    pins(0, [0; 32], 3, &tg0);
    // A signed-head age above max_targets_validity.
    let mut meta = exact_trust::parse_root(&hroot).unwrap().1;
    meta.freshness = FreshnessPolicy::SignedHead { max_age_secs: MAX_SIGNED_HEAD_AGE };
    meta.max_targets_validity = 1000;
    let long = sign_payload(&serialize_root(&meta), &[&a, &b]);
    run(&initial_state(long, 100), 101, None, &make_targets(1, 100, 2100, "g", &[&t]), policy);
    // A caller-built timestamp role with threshold 0 and one key, at a
    // positive floor whose list does not hold that key.
    let mut st = base.clone();
    st.timestamp_seq_floor = 3;
    st.timestamp_floor_keys = Some(vec!["zz".into()]);
    let mut v = record_chain(&st, Some(101), &[], &RingEd25519Verifier, policy).unwrap();
    v.root.timestamp.threshold = 0;
    let r = record_release(&v, Some(101), Some(&stamp(2, 100, 200, &|_| {})), &tg, &RingEd25519Verifier, policy);
    eprintln!("bounds11 caller: {:?}", r.as_ref().map(|x| x.next_state.timestamp_seq_floor).err());
}

// Rotation and self-signature edges: a next root naming another domain, a
// version jump, a next root issued in the future, a next root its own new
// keys do not sign, an overlapping epoch list at floor 0 and 1, a clock at
// a multiple of 256, a time floor in the future for the chain alone and for
// the self-signature check, sixteen bad signatures from one key, and a root
// issued in the future or signed by too few keys checked on its own.
fn bounds12() {
    let (a, b, c, d, t) = (kp(161), kp(162), kp(163), kp(164), kp(165));
    let (s0, s1) = (kp(166), kp(167));
    let policy = VerifierPolicy::default();
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let id = |k: &Ed25519KeyPair| {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(k.public_key().as_ref());
        exact_trust::key_id(&raw)
    };
    let root = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s0], &[&a, &b]);
    let state = initial_state(root.clone(), 100);
    let next_meta = exact_trust::parse_root(&make_root(2, 100, 2000, head, &[&a, &b], &[&t], &[&s0, &s1], &[&a, &b])).unwrap().1;
    let chain = |st: &TrustState, now: u64, next: &[u8]| {
        let r = record_chain(st, Some(now), &[next], &RingEd25519Verifier, policy);
        eprintln!("bounds12 chain: {:?}", r.as_ref().map(|x| x.next_state.timestamp_floor_keys.clone()).map_err(|e| &e.error));
    };
    let mut m = next_meta.clone();
    m.domain = "other.example".into();
    chain(&state, 101, &sign_payload(&serialize_root(&m), &[&a, &b]));
    let mut m = next_meta.clone();
    m.version = 3;
    chain(&state, 101, &sign_payload(&serialize_root(&m), &[&a, &b]));
    let mut m = next_meta.clone();
    m.issued_at = 402;
    chain(&state, 101, &sign_payload(&serialize_root(&m), &[&a, &b]));
    let fresh = make_root(2, 100, 2000, head, &[&c, &d], &[&t], &[&s0], &[&a, &b, &c]);
    chain(&state, 101, &fresh);
    let next = sign_payload(&serialize_root(&next_meta), &[&a, &b]);
    for floor in [0, 1] {
        let mut st = state.clone();
        st.timestamp_seq_floor = floor;
        st.timestamp_floor_keys = Some(vec![id(&s0)]);
        chain(&st, 101, &next);
    }
    let late = make_targets(1, 400, 600, "h", &[&t]);
    let r = record_update(&state, Some(512), &[], None, &late, &RingEd25519Verifier, policy);
    eprintln!("bounds12 now 512: {:?}", r.as_ref().err().map(|e| &e.error));
    let mut st = state.clone();
    st.time_floor = 1000;
    let r = record_chain(&st, Some(101), &[], &RingEd25519Verifier, policy);
    eprintln!("bounds12 floor: {:?}", r.as_ref().err().map(|e| &e.error));
    // Sixteen bad signatures from the one targets key.
    let text = String::from_utf8(make_targets(1, 100, 400, "h", &[&t])).unwrap();
    let payload = text.split_once("\n---\n").unwrap().0.to_string();
    let sigs: Vec<SignatureEntry> = (0..16u8)
        .map(|i| {
            let mut s = [0u8; 64];
            s.copy_from_slice(t.sign(payload.as_bytes()).as_ref());
            s[0] ^= i + 1;
            SignatureEntry { key_id: id(&t), signature: s }
        })
        .collect();
    let env = encode_envelope(&payload, &sigs);
    let r = record_update(&state, Some(101), &[], None, env.as_bytes(), &RingEd25519Verifier, policy);
    eprintln!("bounds12 sixteen: {:?}", r.as_ref().err().map(|e| &e.error));
    // The self-signature check: a time floor in the future, a root issued
    // in the future, a root signed by one of its two keys.
    let mut ahead = exact_trust::parse_root(&root).unwrap().1;
    ahead.issued_at = 1000;
    let ahead = sign_payload(&serialize_root(&ahead), &[&a, &b]);
    let alone = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s0], &[&a]);
    for (bytes, floor) in [(root.clone(), 1000), (ahead, 0), (alone, 0)] {
        let mut st = initial_state(bytes, 100);
        st.time_floor = floor;
        let n = Some(101);
        let dp = packet(0, &st, n, &[], None, &[], policy, Default::default());
        let trace = Trace::default();
        let r = exact_trust::verify_root_self_signature(&st.root_bytes, n, &trace, policy);
        eprintln!("bounds12 self: {:?}", r.as_ref().err());
        emit(dp, trace, None, false, Default::default(), 0, r.as_ref().err());
    }
    // A caller-built automated root whose timestamp role needs two of its
    // two keys, with a timestamp signed by one.
    let auto = FreshnessPolicy::Automated { max_age_secs: 300 };
    let aroot = make_root(1, 100, 2000, auto, &[&a, &b], &[&t], &[&s0, &s1], &[&a, &b]);
    let mut v = record_chain(&initial_state(aroot, 100), Some(101), &[], &RingEd25519Verifier, policy).unwrap();
    v.root.timestamp.threshold = 2;
    let tg = make_targets(1, 100, 400, "h", &[&t]);
    let ts = make_timestamp(1, 100, 200, 1, &tg, &[&s0]);
    let r = record_release(&v, Some(101), Some(&ts), &tg, &RingEd25519Verifier, policy);
    eprintln!("bounds12 caller: {:?}", r.as_ref().err());
}
// The shortest request: empty domain, channel and root bytes, no stamp,
// targets, epoch list or chain. K reads exactly the 352-byte header.
fn bounds13() {
    let policy = VerifierPolicy::default();
    let mut st = initial_state(Vec::new(), 0);
    st.domain.clear();
    st.channel.clear();
    for n in [None, Some(0)] {
        let dp = packet(0, &st, n, &[], None, &[], policy, Default::default());
        assert_eq!(dp.len(), 352);
        let trace = Trace::default();
        let r = exact_trust::verify_root_self_signature(&st.root_bytes, n, &trace, policy);
        eprintln!("bounds13 self: {:?}", r.as_ref().err());
        emit(dp, trace, None, false, Default::default(), 0, r.as_ref().err());
        let r = record_chain(&st, n, &[], &RingEd25519Verifier, policy);
        eprintln!("bounds13 chain: {:?}", r.as_ref().err().map(|e| &e.error));
        let r = record_update(&st, n, &[], None, b"", &RingEd25519Verifier, policy);
        eprintln!("bounds13 update: {:?}", r.as_ref().err().map(|e| &e.error));
    }
}

// An installed root for another domain or channel, sixteen checks of one
// role under a cap above sixteen, and a stage-two root whose targets and
// timestamp roles list no key (the shortest supplied body, 50 bytes).
fn bounds14() {
    let (a, b, t, s0) = (kp(171), kp(172), kp(173), kp(174));
    let head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let root = make_root(1, 100, 2000, head, &[&a, &b], &[&t], &[&s0], &[&a, &b]);
    let state = initial_state(root, 100);
    let tg = make_targets(1, 100, 400, "k", &[&t]);
    for edit in 0..2 {
        let mut st = state.clone();
        if edit == 0 {
            st.domain = "other.domain".into();
        } else {
            st.channel = "beta".into();
        }
        let p = VerifierPolicy::default();
        let r = record_update(&st, Some(101), &[], None, &tg, &RingEd25519Verifier, p);
        eprintln!("bounds14 installed: {:?}", r.as_ref().err().map(|e| &e.error));
        let r = record_chain(&st, Some(101), &[], &RingEd25519Verifier, p);
        eprintln!("bounds14 installed chain: {:?}", r.as_ref().err().map(|e| &e.error));
    }
    let text = String::from_utf8(tg.clone()).unwrap();
    let payload = text.split_once("\n---\n").unwrap().0.to_string();
    let mut raw = [0u8; 32];
    raw.copy_from_slice(t.public_key().as_ref());
    let sigs: Vec<SignatureEntry> = (0..16u8)
        .map(|i| {
            let mut s = [0u8; 64];
            s.copy_from_slice(t.sign(payload.as_bytes()).as_ref());
            s[0] ^= i + 1;
            SignatureEntry { key_id: exact_trust::key_id(&raw), signature: s }
        })
        .collect();
    let env = encode_envelope(&payload, &sigs);
    for cap in [17, usize::MAX] {
        let mut p = VerifierPolicy::default();
        p.max_sig_checks_per_role = cap;
        let r = record_update(&state, Some(101), &[], None, env.as_bytes(), &RingEd25519Verifier, p);
        eprintln!("bounds14 cap {cap}: {:?}", r.as_ref().err().map(|e| &e.error));
    }
    let p = VerifierPolicy::default();
    let mut v = record_chain(&state, Some(101), &[], &RingEd25519Verifier, p).unwrap();
    v.root.targets = RoleKeys { threshold: 0, keys: vec![] };
    v.root.timestamp = RoleKeys { threshold: 0, keys: vec![] };
    let r = record_release(&v, Some(101), None, &tg, &RingEd25519Verifier, p);
    eprintln!("bounds14 empty roles: {:?}", r.as_ref().map(|x| x.next_state.targets_seq_floor).err());
    // A cap of zero checks, and a caller-built timestamp key with an empty
    // ID, the last 36 bytes of the stage-two body.
    let mut zero = VerifierPolicy::default();
    zero.max_sig_checks_per_role = 0;
    let r = record_update(&state, Some(101), &[], None, &tg, &RingEd25519Verifier, zero);
    eprintln!("bounds14 cap 0: {:?}", r.as_ref().err().map(|e| &e.error));
    let mut v = record_chain(&state, Some(101), &[], &RingEd25519Verifier, p).unwrap();
    let mut key = [0u8; 32];
    key.copy_from_slice(s0.public_key().as_ref());
    v.root.timestamp = RoleKeys { threshold: 1, keys: vec![PublicKeyEntry { key_id: String::new(), public_key: key }] };
    let r = record_release(&v, Some(101), None, &tg, &RingEd25519Verifier, p);
    eprintln!("bounds14 empty id: {:?}", r.as_ref().map(|x| x.next_state.targets_seq_floor).err());
}
