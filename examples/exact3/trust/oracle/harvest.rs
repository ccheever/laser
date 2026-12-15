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
