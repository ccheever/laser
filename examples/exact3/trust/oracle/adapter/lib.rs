// The scratch build appends the original public data declarations.
// K owns parsing, serialization, hashes, the policy and all signature work.
#[allow(dead_code, unused_imports)]
mod k;
// Counts cross to K as 64-bit words.
const _: () = assert!(usize::BITS == 64);
#[link(name = "trust_k", kind = "static")]
extern "C" {}
const PART: usize = 1 << 30;
impl Ed25519Verifier for RingEd25519Verifier {
    fn verify(&self, key: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        if msg.len() <= PART {
            return k::trust_ed25519(key, msg, sig).unwrap();
        }
        let mut state = [0u64; 8];
        let first = PART - 64;
        assert!(k::trust_ed25519_part(key, sig, &msg[..first], &mut state, 0).unwrap());
        let mut before = first;
        while msg.len() - before > PART {
            assert!(k::trust_ed25519_part(
                key,
                sig,
                &msg[before..before + PART],
                &mut state,
                before as u64,
            )
            .unwrap());
            before += PART;
        }
        k::trust_ed25519_last(key, sig, &msg[before..], &mut state, before as u64).unwrap()
    }
}
pub fn valid_origin_url(s: &str, allow: bool) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() <= PART {
        return k::trust_valid_origin_url(bytes, allow).unwrap();
    }
    let head_len = bytes.len().min(512);
    let head = &bytes[..head_len];
    let Some(scheme_end) = head.windows(3).position(|w| w == b"://").map(|i| i + 3) else {
        return false;
    };
    let Some(rel_slash) = head[scheme_end..].iter().position(|&b| b == b'/') else {
        // Authority exceeds 500 bytes, well past the 259-byte max DNS+port.
        return k::trust_valid_origin_url(head, allow).unwrap();
    };
    let slash = scheme_end + rel_slash;
    if !k::trust_valid_origin_url(&bytes[..slash], allow).unwrap() {
        return false;
    }
    let mut need = 0u32;
    for chunk in bytes[slash..].chunks(PART) {
        need = k::trust_path_part(chunk, need).unwrap();
        if need == 255 {
            return false;
        }
    }
    need == 0
}
pub fn sha256_bytes(s: &[u8]) -> [u8; 32] {
    let mut h = [0; 32];
    if s.len() <= PART {
        assert_eq!(k::trust_sha256_bytes(s, &mut h).unwrap(), 32);
        return h;
    }
    let mut state = [0u32; 8];
    let mut before = 0usize;
    while s.len() - before > PART {
        assert!(k::trust_sha256_part(&mut state, &s[before..before + PART], before as u64).unwrap());
        before += PART;
    }
    assert_eq!(
        k::trust_sha256_last(&mut state, &s[before..], before as u64, &mut h).unwrap(),
        32
    );
    h
}
pub fn sha256_hex(s: &[u8]) -> String {
    let mut h = [0; 64];
    if s.len() <= PART {
        assert_eq!(k::trust_sha256_hex(s, &mut h).unwrap(), 64);
    } else {
        let bytes = sha256_bytes(s);
        assert_eq!(k::trust_encode(&bytes, &mut h).unwrap(), 64);
    }
    String::from_utf8(h.into()).unwrap()
}
pub fn key_id(key: &[u8; 32]) -> String {
    let mut h = [0; 64];
    assert_eq!(k::trust_key_id(key, &mut h).unwrap(), 64);
    String::from_utf8(h.into()).unwrap()
}
fn id(bin: &[u8]) -> String {
    let mut h = [0; 64];
    assert_eq!(k::trust_encode(bin, &mut h).unwrap(), 64);
    String::from_utf8(h.into()).unwrap()
}
type Meta = [u64; 32];
type Bank = [u8; 3168];
fn error(r: &[u64], src: &[u8], s: Option<&TrustState>, role: &'static str) -> TrustError {
    use TrustError::*;
    let [a, b, c]: [u64; 3] = r[2..5].try_into().unwrap();
    let code = r[0] as usize;
    match code {
        1 => Oversized {
            role,
            limit: a as usize,
        },
        20 | 21 | 31 | 33 | 35 | 42 => InvalidPolicy {
            detail: DETAILS[code],
        },
        2..=41 => Malformed {
            role,
            detail: DETAILS[code],
        },
        43 | 44 => TimestampBindingMismatch {
            detail: DETAILS[code],
        },
        45 => ClockUnavailable,
        46 => ClockRollback {
            now: a,
            time_floor: b,
        },
        47 => FutureTimestamp {
            role,
            issued_at: a,
            now: b,
        },
        48 => ChainTooLong {
            steps: a as usize,
            max: b as usize,
        },
        49 => VersionJump {
            expected: a,
            got: b,
        },
        50 | 51 => {
            let got = String::from_utf8(src[64..64 + a as usize].to_vec()).unwrap();
            if code == 50 {
                DomainMismatch {
                    expected: s.unwrap().domain.clone(),
                    got,
                }
            } else {
                ChannelMismatch {
                    expected: s.unwrap().channel.clone(),
                    got,
                }
            }
        }
        52 => InsufficientSignatures {
            role,
            valid: a as usize,
            required: b as usize,
        },
        53 => RootExpired {
            version: a,
            expires_at: b,
            now: c,
        },
        54 => TimestampRequired,
        55 => TimestampExpired {
            expires_at: a,
            now: b,
        },
        56 => TimestampRollback { seq: a, floor: b },
        57 => TargetsExpired {
            expires_at: a,
            now: b,
        },
        58 => TargetsRollback { seq: a, floor: b },
        59 => ImmutableConflict { seq: a },
        60 => ValidityExceedsPolicy {
            role,
            span: a,
            max: b,
        },
        61 => WorkBoundExceeded {
            checks: a as usize,
            max: b as usize,
        },
        _ => panic!("invalid ABI status {code}"),
    }
}
fn parse<'a>(
    s: &'a [u8],
    tag: u32,
    role: &'static str,
    limit: usize,
) -> Result<(Envelope<'a>, Meta, Bank), TrustError> {
    let mut m = [0; 32];
    let mut b = [0; 3168];
    let lim = limit.min(u32::MAX as usize) as u32;
    let slice = if s.len() > u32::MAX as usize && limit < u32::MAX as usize {
        &s[..limit + 1]
    } else {
        s
    };
    let code = k::trust_parse(slice, tag, lim, &mut m, &mut b).unwrap();
    if code != 0 {
        return Err(error(
            &[code as u64, 0, limit as u64, 0, 0],
            &[],
            None,
            role,
        ));
    }
    let payload = std::str::from_utf8(&s[..m[1] as usize]).unwrap();
    let signatures = b[1632..]
        .chunks_exact(96)
        .take(m[2] as usize)
        .map(|v| SignatureEntry {
            key_id: id(&v[..32]),
            signature: v[32..].try_into().unwrap(),
        })
        .collect();
    Ok((
        Envelope {
            payload,
            signatures,
        },
        m,
        b,
    ))
}
pub fn parse_envelope<'a>(
    s: &'a [u8],
    role: &'static str,
    limit: usize,
) -> Result<Envelope<'a>, TrustError> {
    Ok(parse(s, 0, role, limit)?.0)
}
fn text_field(m: &Meta, s: &[u8], i: usize) -> String {
    String::from_utf8(s[m[i] as usize..(m[i] + m[i + 1]) as usize].to_vec()).unwrap()
}
pub fn parse_root(s: &[u8]) -> Result<(Envelope<'_>, RootMetadata), TrustError> {
    let (e, m, b) = parse(s, 1, "root", ROOT_LIMIT)?;
    let role = |i: usize| RoleKeys {
        threshold: m[13 + 2 * i] as u8,
        keys: b[96 + 512 * i..]
            .chunks_exact(64)
            .take(m[14 + 2 * i] as usize)
            .map(|v| PublicKeyEntry {
                key_id: id(&v[..32]),
                public_key: v[32..].try_into().unwrap(),
            })
            .collect(),
    };
    let max_age_secs = m[11];
    let freshness = if m[10] == 1 {
        FreshnessPolicy::Automated { max_age_secs }
    } else {
        FreshnessPolicy::SignedHead { max_age_secs }
    };
    Ok((
        e,
        RootMetadata {
            domain: text_field(&m, s, 3),
            channel: text_field(&m, s, 5),
            version: m[7],
            issued_at: m[8],
            expires_at: m[9],
            freshness,
            max_targets_validity: m[12],
            root: role(0),
            targets: role(1),
            timestamp: role(2),
        },
    ))
}
pub fn parse_targets(s: &[u8]) -> Result<(Envelope<'_>, TargetsMetadata), TrustError> {
    let (e, m, b) = parse(s, 2, "targets", TARGETS_LIMIT)?;
    Ok((
        e,
        TargetsMetadata {
            domain: text_field(&m, s, 3),
            channel: text_field(&m, s, 5),
            sequence: m[7],
            issued_at: m[8],
            expires_at: m[9],
            target: text_field(&m, s, 19),
            commit: text_field(&m, s, 21),
            manifest_sha256: b[..32].try_into().unwrap(),
            manifest_bytes: m[23],
            core_sha256: (m[24] != 0).then(|| b[32..64].try_into().unwrap()),
            qualification_sha256: (m[25] != 0).then(|| b[64..96].try_into().unwrap()),
        },
    ))
}
pub fn parse_timestamp(s: &[u8]) -> Result<(Envelope<'_>, TimestampMetadata), TrustError> {
    let (e, m, b) = parse(s, 3, "timestamp", TIMESTAMP_LIMIT)?;
    Ok((
        e,
        TimestampMetadata {
            domain: text_field(&m, s, 3),
            channel: text_field(&m, s, 5),
            timestamp_seq: m[7],
            issued_at: m[8],
            expires_at: m[9],
            targets_sequence: m[23],
            targets_sha256: b[..32].try_into().unwrap(),
        },
    ))
}
fn common(
    domain: &str,
    channel: &str,
    seq: u64,
    issued: u64,
    expires: u64,
) -> (Vec<u8>, Meta, Bank) {
    let mut m = [0; 32];
    m[3..10].copy_from_slice(&[
        0,
        domain.len() as u64,
        domain.len() as u64,
        channel.len() as u64,
        seq,
        issued,
        expires,
    ]);
    (
        [domain.as_bytes(), channel.as_bytes()].concat(),
        m,
        [0; 3168],
    )
}
fn text(size: usize, write: impl FnOnce(&mut [u8]) -> Result<u32, k::LaserError>) -> String {
    let mut dst = vec![0; size];
    let n = write(&mut dst).unwrap();
    assert_ne!(n, 0);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn serialize_root(r: &RootMetadata) -> String {
    let (s, mut m, _) = common(&r.domain, &r.channel, r.version, r.issued_at, r.expires_at);
    (m[10], m[11]) = match r.freshness {
        FreshnessPolicy::Automated { max_age_secs } => (1, max_age_secs),
        FreshnessPolicy::SignedHead { max_age_secs } => (2, max_age_secs),
    };
    m[12] = r.max_targets_validity;
    let mut b = Vec::new();
    m[30] = 1;
    for (i, role) in [&r.root, &r.targets, &r.timestamp].into_iter().enumerate() {
        m[13 + i * 2] = role.threshold as u64;
        m[14 + i * 2] = role.keys.len() as u64;
        m[26 + i] = b.len() as u64;
        for key in &role.keys {
            b.extend((key.key_id.len() as u32).to_le_bytes());
            b.extend(key.key_id.as_bytes());
            b.extend(key.public_key);
        }
    }
    text(512 + s.len() + 2 * b.len(), |dst| {
        k::trust_serialize_root(&s, &m, &b, dst)
    })
}
pub fn serialize_targets(t: &TargetsMetadata) -> String {
    let (mut s, mut m, mut b) =
        common(&t.domain, &t.channel, t.sequence, t.issued_at, t.expires_at);
    for (i, name) in [(19, &t.target), (21, &t.commit)] {
        m[i] = s.len() as u64;
        m[i + 1] = name.len() as u64;
        s.extend(name.as_bytes());
    }
    b[..32].copy_from_slice(&t.manifest_sha256);
    m[23] = t.manifest_bytes;
    if let Some(v) = t.core_sha256 {
        m[24] = 1;
        b[32..64].copy_from_slice(&v);
    }
    if let Some(v) = t.qualification_sha256 {
        m[25] = 1;
        b[64..96].copy_from_slice(&v);
    }
    text(TARGETS_LIMIT + s.len(), |dst| {
        k::trust_serialize_targets(&s, &m, &b, dst)
    })
}
pub fn serialize_timestamp(t: &TimestampMetadata) -> String {
    let (s, mut m, mut b) = common(
        &t.domain,
        &t.channel,
        t.timestamp_seq,
        t.issued_at,
        t.expires_at,
    );
    m[23] = t.targets_sequence;
    b[..32].copy_from_slice(&t.targets_sha256);
    text(TIMESTAMP_LIMIT + s.len(), |dst| {
        k::trust_serialize_timestamp(&s, &m, &b, dst)
    })
}
pub fn encode_envelope(payload: &str, sigs: &[SignatureEntry]) -> String {
    let mut b = Vec::new();
    for sig in sigs {
        b.extend((sig.key_id.len() as u32).to_le_bytes());
        b.extend(sig.key_id.as_bytes());
        b.extend(sig.signature);
    }
    text(payload.len() + 5 + 2 * b.len(), |dst| {
        k::trust_encode_rows(payload.as_bytes(), &b, sigs.len() as u32, dst)
    })
}
type Reply = [u64; 17];
fn unpack(s: &TrustState, r: &Reply, b: &[u8]) -> TrustState {
    TrustState {
        domain: s.domain.clone(),
        channel: s.channel.clone(),
        root_version: r[6],
        root_bytes: if r[16] == 0 {
            s.root_bytes.clone()
        } else {
            b[192..192 + r[16] as usize].to_vec()
        },
        timestamp_seq_floor: r[7],
        timestamp_sha256: (r[10] != 0).then(|| b[..32].try_into().unwrap()),
        timestamp_floor_keys: match r[11] {
            u64::MAX => None,
            n if n > 32 => s.timestamp_floor_keys.clone(),
            n => {
                let mut pos = 8384;
                Some(
                    (0..n)
                        .map(|_| {
                            let len =
                                u32::from_le_bytes(b[pos..pos + 4].try_into().unwrap()) as usize;
                            pos += 4;
                            let id = String::from_utf8(b[pos..pos + len].to_vec()).unwrap();
                            pos += len;
                            id
                        })
                        .collect(),
                )
            }
        },
        targets_seq_floor: r[8],
        targets_sha256: b[32..64].try_into().unwrap(),
        time_floor: r[9],
    }
}
fn invoke(
    s: &TrustState,
    data: Vec<u8>,
    verifier: &dyn Ed25519Verifier,
) -> Result<(Reply, Vec<u8>), UpdateError> {
    let mut r = [0; 17];
    let mut dst = vec![0; 16480 + data.len()];
    let mut transcript = vec![1];
    loop {
        match k::trust_dispatch(&data, &transcript, &mut r, &mut dst).unwrap() {
            98 => {
                if r[3] != 0 {
                    // Rust adds one to the caller's count before this call.
                    // The same add here panics or wraps as the build's
                    // overflow checks say, with Rust's own message.
                    let _ = std::hint::black_box(usize::MAX) + 1;
                }
                let stop = 96 + r[2] as usize;
                let verdict = verifier.verify(
                    dst[..32].try_into().unwrap(),
                    &dst[96..stop],
                    dst[32..96].try_into().unwrap(),
                );
                transcript.push(verdict as u8);
                transcript.extend(&dst[..stop]);
                dst.fill(0);
            }
            0 => return Ok((r, dst)),
            _ => {
                let role = [
                    "",
                    "root",
                    "targets",
                    "timestamp",
                    "root-prev",
                    "root-next",
                    "root-self",
                ][r[1] as usize];
                return Err(UpdateError {
                    error: error(&r, &dst, Some(s), role),
                    rotated_root: (r[5] != 0).then(|| Box::new(unpack(s, &r, &dst))),
                });
            }
        }
    }
}
fn counts(r: &Reply) -> VerificationCounts {
    VerificationCounts {
        root_steps: r[12] as usize,
        root_sig_checks: r[13] as usize,
        total_sig_checks: r[14] as usize,
    }
}
fn release_result(
    s: &TrustState,
    r: Reply,
    dst: Vec<u8>,
    targets: &[u8],
    root: Option<&RootMetadata>,
) -> VerifiedOutcome {
    let next_state = unpack(s, &r, &dst);
    VerifiedOutcome {
        root: root
            .cloned()
            .unwrap_or_else(|| parse_root(&next_state.root_bytes).unwrap().1),
        targets: parse_targets(targets).unwrap().1,
        targets_sha256: next_state.targets_sha256,
        next_state,
        counts: counts(&r),
        warnings: vec!["signed-head validity exceeds 30-day default window"; r[15] as usize],
    }
}
pub fn verify_root_self_signature(
    bytes: &[u8],
    n: Option<u64>,
    v: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<RootMetadata, TrustError> {
    let s = TrustState {
        domain: String::new(),
        channel: String::new(),
        root_version: 0,
        root_bytes: bytes.to_vec(),
        timestamp_seq_floor: 0,
        timestamp_sha256: None,
        timestamp_floor_keys: None,
        targets_seq_floor: 0,
        targets_sha256: [0; 32],
        time_floor: 0,
    };
    invoke(
        &s,
        packet(0, &s, n, &[], None, &[], p, Default::default()),
        v,
    )
    .map_err(|e| e.error)?;
    Ok(parse_root(bytes)?.1)
}
pub fn verify_root_chain(
    s: &TrustState,
    n: Option<u64>,
    c: &[&[u8]],
    v: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<VerifiedRoot, UpdateError> {
    let (r, dst) = invoke(s, packet(1, s, n, c, None, &[], p, Default::default()), v)?;
    let next_state = unpack(s, &r, &dst);
    Ok(VerifiedRoot {
        root: parse_root(&next_state.root_bytes).unwrap().1,
        next_state,
        rotated: r[5] != 0,
        counts: counts(&r),
    })
}
pub fn verify_release(
    root: &VerifiedRoot,
    n: Option<u64>,
    ts: Option<&[u8]>,
    g: &[u8],
    v: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<VerifiedOutcome, TrustError> {
    let s = &root.next_state;
    let (r, dst) = invoke(s, release_packet(root, n, ts, g, p), v).map_err(|e| e.error)?;
    Ok(release_result(s, r, dst, g, Some(&root.root)))
}
pub fn verify_update(
    s: &TrustState,
    n: Option<u64>,
    c: &[&[u8]],
    ts: Option<&[u8]>,
    g: &[u8],
    v: &dyn Ed25519Verifier,
    p: VerifierPolicy,
) -> Result<VerifiedOutcome, UpdateError> {
    let (r, dst) = invoke(s, packet(3, s, n, c, ts, g, p, Default::default()), v)?;
    Ok(release_result(s, r, dst, g, None))
}
