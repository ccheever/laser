// Generated metadata sets, compiled after the explorer's helpers against the
// unmodified crate and against the adapter. Each side writes one line per
// block of sets: a hash over every result's Debug text, every panic message
// and every verifier call in order. `MANY_DUMP=N` prints set N in full.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};

const DAY: u64 = 86_400;

fn fnv(h: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *h ^= *b as u64;
        *h = h.wrapping_mul(0x100_0000_01b3);
    }
}
fn hexs(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 15) as usize] as char);
    }
    s
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len() as u64) as usize]
    }
}

// Most sets use a stand-in for Ed25519, since verify.rs consumes only the
// verdict: a signature names its key and a hash of its message. Variants 0
// and 255 are accepted, so one key can offer two accepted signatures.
fn stand_in(key: &[u8; 32], msg: &[u8], variant: u8) -> [u8; 64] {
    let mut sig = [0u8; 64];
    sig[..32].copy_from_slice(key);
    let mut h = 0xcbf2_9ce4_8422_2325;
    fnv(&mut h, msg);
    sig[32..40].copy_from_slice(&h.to_le_bytes());
    sig[40] = variant;
    sig
}
struct Checker {
    real: bool,
    trace: std::cell::Cell<u64>,
    calls: std::cell::Cell<u64>,
}
impl Ed25519Verifier for Checker {
    fn verify(&self, key: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        let mut h = self.trace.get();
        fnv(&mut h, key);
        fnv(&mut h, msg);
        fnv(&mut h, sig);
        self.trace.set(h);
        self.calls.set(self.calls.get() + 1);
        if self.real {
            RingEd25519Verifier.verify(key, msg, sig)
        } else {
            *sig == stand_in(key, msg, 0) || *sig == stand_in(key, msg, 255)
        }
    }
}
struct Key {
    public: [u8; 32],
    id: String,
    pair: Option<Ed25519KeyPair>,
}
fn pool(real: bool) -> Vec<Key> {
    let mut keys: Vec<Key> = (0..10u8)
        .map(|i| {
            if real {
                let pair = kp(60 + i);
                let entry = pub_entry(&pair);
                Key {
                    public: entry.public_key,
                    id: entry.key_id,
                    pair: Some(pair),
                }
            } else {
                let public = [i.wrapping_mul(37).wrapping_add(11); 32];
                Key {
                    public,
                    id: key_id(&public),
                    pair: None,
                }
            }
        })
        .collect();
    keys.sort_by(|a, b| a.id.cmp(&b.id));
    keys
}
fn sign(k: &Key, msg: &[u8], variant: u8) -> [u8; 64] {
    match &k.pair {
        None => stand_in(&k.public, msg, variant),
        Some(pair) => {
            let mut s = [0u8; 64];
            s.copy_from_slice(pair.sign(msg).as_ref());
            s[40] ^= variant;
            s
        }
    }
}

#[derive(Clone)]
struct Role {
    threshold: u64,
    keys: Vec<usize>,
}
fn role(g: &mut Rng, empty_percent: u64) -> Role {
    let n = if g.chance(empty_percent) {
        0
    } else {
        match g.below(40) {
            0 => 8,
            1 => 9,
            _ => 1 + g.below(4),
        }
    };
    let mut keys: Vec<usize> = Vec::new();
    while (keys.len() as u64) < n {
        let k = g.below(10) as usize;
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    keys.sort();
    match g.below(160) {
        0 if keys.len() > 1 => keys.swap(0, 1),
        1 if !keys.is_empty() => {
            let k = keys[0];
            keys.insert(0, k);
        }
        _ => {}
    }
    let n = keys.len() as u64;
    let threshold = match g.below(160) {
        0 => 0,
        1 => n + 1,
        2 => 255,
        3 => 256,
        _ if n == 0 => 0,
        _ => 1 + g.below(n.min(3)),
    };
    Role { threshold, keys }
}
#[derive(Clone)]
struct RootSpec {
    domain: String,
    channel: String,
    version: u64,
    issued: u64,
    expires: u64,
    fresh: String,
    mtv: u64,
    roles: [Role; 3],
}
fn root_payload(r: &RootSpec, pool: &[Key]) -> String {
    let mut o = format!(
        "exact-trust-v1:root\ndomain {}\nchannel {}\nversion {}\nissued_at {}\nexpires_at {}\nfreshness {}\nmax_targets_validity {}\n",
        r.domain, r.channel, r.version, r.issued, r.expires, r.fresh, r.mtv
    );
    for (name, role) in ["root", "targets", "timestamp"].iter().zip(&r.roles) {
        let _ = write!(o, "{name}_threshold {}\n{name}_keys {}\n", role.threshold, role.keys.len());
        for &k in &role.keys {
            let _ = writeln!(o, "{} {}", pool[k].id, hexs(&pool[k].public));
        }
    }
    o.pop();
    o
}
fn envelope(payload: &str, sigs: &[(String, [u8; 64])]) -> Vec<u8> {
    let mut o = String::from(payload);
    o.push_str("\n---\n");
    for (id, sig) in sigs {
        let _ = writeln!(o, "sig {} {}", id, hexs(sig));
    }
    o.into_bytes()
}
// Signatures for each role that must accept the payload: at, under and over
// its threshold, with bogus copies ahead of a valid one, repeated pairs, two
// accepted signatures from one key, keys outside the role and none at all.
fn sigs(g: &mut Rng, pool: &[Key], payload: &str, roles: &[&Role]) -> Vec<(String, [u8; 64])> {
    let mut out: Vec<(String, [u8; 64])> = Vec::new();
    let msg = payload.as_bytes();
    for role in roles {
        let want = match g.below(20) {
            0 => role.threshold.saturating_sub(1),
            1 | 2 => role.threshold,
            _ => role.keys.len() as u64,
        };
        for &k in role.keys.iter().take(want.min(16) as usize) {
            let key = &pool[k];
            let id = || key.id.clone();
            match g.below(28) {
                0 => out.push((id(), sign(key, msg, 1))),
                1 => {
                    out.push((id(), sign(key, msg, 1)));
                    out.push((id(), sign(key, msg, 0)));
                }
                2 => {
                    out.push((id(), sign(key, msg, 0)));
                    out.push((id(), sign(key, msg, 0)));
                }
                3 => {
                    out.push((id(), sign(key, msg, 0)));
                    out.push((id(), sign(key, msg, 255)));
                }
                4 => {
                    for v in 1..=g.below(17) as u8 {
                        out.push((id(), sign(key, msg, v)));
                    }
                    out.push((id(), sign(key, msg, 0)));
                }
                _ => out.push((id(), sign(key, msg, 0))),
            }
        }
    }
    match g.below(40) {
        0 => {
            let k = &pool[g.below(10) as usize];
            out.insert(0, (k.id.clone(), sign(k, msg, 0)));
        }
        1 => out.push((hexs(&[0xab; 32]), [3; 64])),
        2 => out.reverse(),
        3 => out.clear(),
        _ => {}
    }
    out
}
// One edit of one line of a payload before it is signed, so a field that
// still parses reaches the checks behind the parser.
fn mutate(g: &mut Rng, payload: &mut String) {
    let mut lines: Vec<String> = payload.split('\n').map(str::to_string).collect();
    let i = g.below(lines.len() as u64) as usize;
    match g.below(14) {
        0 => {
            lines.remove(i);
        }
        1 => {
            let l = lines[i].clone();
            lines.insert(i, l);
        }
        2 => {
            if i + 1 < lines.len() {
                lines.swap(i, i + 1)
            }
        }
        3 => lines.insert(i, String::new()),
        4 => lines[i].push(' '),
        5 => lines[i] = lines[i].replace(' ', "  "),
        6 => lines[i] = lines[i].to_uppercase(),
        7 => lines[i].push('\r'),
        8 => lines.push("unknown_field 1".into()),
        _ => {
            let key = lines[i].split(' ').next().unwrap_or("").to_string();
            let value = g.pick(&[
                "",
                "x",
                "-1",
                "+1",
                "007",
                "0",
                "1",
                "255",
                "256",
                "18446744073709551615",
                "18446744073709551616",
                "automated:300",
                "signed-head:300",
                "automated:x",
                "\u{e9}",
                "a b",
            ]);
            lines[i] = if value.is_empty() && g.chance(50) {
                key
            } else {
                format!("{key} {value}")
            };
        }
    }
    *payload = lines.join("\n");
}
// One edit of the bytes of a signed document, including each size limit and
// one byte past it.
fn damage(g: &mut Rng, doc: &mut Vec<u8>) {
    if doc.is_empty() {
        return;
    }
    let i = g.below(doc.len() as u64) as usize;
    match g.below(8) {
        0 => doc[i] ^= 1 << g.below(8),
        1 => doc.truncate(i),
        2 => doc[i] = 0xff,
        3 => doc.insert(i, b'\n'),
        4 => {
            doc.remove(i);
        }
        5 => doc.extend_from_slice(b"sig zz zz\n"),
        6 => doc.resize(g.pick(&[2_048usize, 2_049, 8_192, 8_193, 16_384, 16_385]), b'\n'),
        _ => doc.push(b'\n'),
    }
}
fn ident(g: &mut Rng, usual: &str) -> String {
    match g.below(70) {
        0 => "a".repeat(128),
        1 => "a".repeat(129),
        2 => "bad ident".into(),
        3 => "other".into(),
        4 => "A.b-c_d/e:9".into(),
        5 => "\u{e9}".into(),
        _ => usual.into(),
    }
}
fn issued(g: &mut Rng, now: u64) -> u64 {
    match g.below(50) {
        0 => now + 300,
        1 => now + 301,
        2 => 0,
        3 => now,
        4 => u64::MAX - 1,
        _ => now - 1,
    }
}
fn root_expires(g: &mut Rng, now: u64, issued: u64) -> u64 {
    match g.below(50) {
        0 => now,
        1 => now + 1,
        2 => issued,
        3 => u64::MAX,
        4 => now - 1,
        _ => now + 1900,
    }
}
// The epoch ids a caller may hold: none, the root's own, foreign ones, ids
// that are no key id, at and past the bound of 32, sorted or not, repeated.
fn epoch(g: &mut Rng, pool: &[Key]) -> Option<Vec<String>> {
    if g.chance(35) {
        return None;
    }
    let n = g.pick(&[0u64, 1, 1, 2, 3, 8, 30, 31, 32, 33, 34, 40]);
    let foreign = g.chance(40);
    let mut ids: Vec<String> = (0..n)
        .map(|j| match g.below(16) {
            0..=5 if !foreign => pool[g.below(10) as usize].id.clone(),
            6 => "not-a-key-id".into(),
            7 => pool[g.below(10) as usize].id.to_uppercase(),
            8 => String::new(),
            9 => "\u{1f980}".repeat(40),
            _ => format!("{:064x}", j * 7919 + g.below(3)),
        })
        .collect();
    if g.chance(60) {
        ids.sort();
    }
    if g.chance(50) {
        ids.dedup();
    }
    Some(ids)
}
// A role no parser returns: any threshold, repeated and foreign ids, ids in
// upper case, an id beside another key's bytes, more keys than a root holds.
fn wild_role(g: &mut Rng, pool: &[Key]) -> RoleKeys {
    let n = g.pick(&[0u64, 1, 2, 3, 4, 9, 20, 40]);
    let keys = (0..n)
        .map(|_| {
            let k = &pool[g.below(10) as usize];
            let (key_id, public_key) = match g.below(10) {
                0 => ("foreign".to_string(), k.public),
                1 => (k.id.to_uppercase(), k.public),
                2 => (k.id.clone(), pool[g.below(10) as usize].public),
                3 => (String::new(), [0; 32]),
                4 => (format!("{} ", k.id), k.public),
                _ => (k.id.clone(), k.public),
            };
            PublicKeyEntry { key_id, public_key }
        })
        .collect();
    RoleKeys {
        threshold: g.pick(&[0u8, 1, 1, 2, 2, 3, 255]),
        keys,
    }
}
fn edit(g: &mut Rng, pool: &[Key], vr: &mut VerifiedRoot, now: u64) {
    for _ in 0..g.below(3) + 1 {
        match g.below(16) {
            0 => vr.root.targets = wild_role(g, pool),
            1 => vr.root.timestamp = wild_role(g, pool),
            2 => vr.root.targets.threshold = g.pick(&[0u8, 1, 2, 3, 255]),
            3 => vr.root.timestamp.threshold = g.pick(&[0u8, 1, 2, 3, 255]),
            4 => vr.root.expires_at = g.pick(&[0, now, now + 1, u64::MAX]),
            5 => {
                vr.root.freshness = match vr.root.freshness {
                    FreshnessPolicy::Automated { max_age_secs } => {
                        FreshnessPolicy::SignedHead { max_age_secs }
                    }
                    FreshnessPolicy::SignedHead { max_age_secs } => {
                        FreshnessPolicy::Automated { max_age_secs }
                    }
                }
            }
            6 => vr.root.max_targets_validity = g.pick(&[0, 1, 300, u64::MAX]),
            7 => vr.root.version = g.next(),
            8 => {
                vr.next_state.root_bytes = match g.below(3) {
                    0 => Vec::new(),
                    1 => vec![1; 9000],
                    _ => b"garbage".to_vec(),
                }
            }
            9 => vr.next_state.timestamp_floor_keys = epoch(g, pool),
            10 => {
                vr.counts = VerificationCounts {
                    root_steps: g.pick(&[0usize, 5, usize::MAX]),
                    root_sig_checks: g.pick(&[0usize, 9, usize::MAX]),
                    total_sig_checks: g.pick(&[0usize, 7, usize::MAX - 17, usize::MAX - 1, usize::MAX]),
                }
            }
            11 => vr.next_state.timestamp_seq_floor = g.pick(&[0, 3, 4, 5, u64::MAX]),
            12 => vr.next_state.time_floor = g.pick(&[0, now + 300, now + 301, u64::MAX]),
            13 => vr.root.domain = String::new(),
            14 => vr.next_state.targets_sha256 = [0; 32],
            _ => vr.rotated = !vr.rotated,
        }
    }
}
fn name(e: &TrustError) -> String {
    let text = format!("{e:?}");
    text.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string()
}
fn message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic without a message".into()
    }
}

// Set `index`: its result text and the name of its outcome.
fn one(index: u64, fake: &[Key], real: &[Key], dump: bool) -> (String, String) {
    let mut g = Rng(index.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x1193);
    let is_real = index % 2000 == 1999;
    let pool = if is_real { real } else { fake };
    let v = Checker {
        real: is_real,
        trace: Default::default(),
        calls: Default::default(),
    };
    let base = g.pick(&[1_000u64, 1_700_000_000]);
    let now = base + 101;
    let dom = ident(&mut g, "exact.toolchain");
    let chan = ident(&mut g, "stable");
    let auto = g.chance(50);
    let age = if auto {
        g.pick(&[300u64, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 1, DAY, DAY + 1, 0])
    } else {
        g.pick(&[300u64, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 300, 1, 90 * DAY, 90 * DAY + 1, 0, 30 * DAY + 1])
    };
    let fresh = if auto {
        format!("automated:{age}")
    } else {
        format!("signed-head:{age}")
    };
    let mtv = if g.chance(85) {
        90 * DAY
    } else {
        g.pick(&[300, 299, 1, 0, 90 * DAY + 1, 31 * DAY])
    };
    let ts_empty = if auto { 3 } else { 40 };
    let first_issued = issued(&mut g, now);
    let spec = RootSpec {
        domain: dom.clone(),
        channel: chan.clone(),
        version: g.pick(&[1u64, 1, 1, 1, 1, 1, 2, 7, u64::MAX - 1, u64::MAX]),
        issued: first_issued,
        expires: root_expires(&mut g, now, first_issued),
        fresh,
        mtv,
        roles: [role(&mut g, 1), role(&mut g, 1), role(&mut g, ts_empty)],
    };
    let mut payload = root_payload(&spec, pool);
    if g.chance(4) {
        mutate(&mut g, &mut payload);
    }
    let mut installed = envelope(&payload, &sigs(&mut g, pool, &payload, &[&spec.roles[0]]));
    if g.chance(2) {
        damage(&mut g, &mut installed);
    }
    let steps = match g.below(200) {
        0 => 16,
        1 => 17,
        2..=79 => 1,
        80..=99 => 2,
        100..=109 => 3,
        _ => 0,
    };
    let mut chain: Vec<Vec<u8>> = Vec::new();
    let mut cur = spec.clone();
    for _ in 0..steps {
        let mut next = cur.clone();
        next.version = match g.below(40) {
            0 => cur.version,
            1 => cur.version.wrapping_add(2),
            2 => 0,
            _ => cur.version.wrapping_add(1),
        };
        if g.chance(50) {
            next.roles[2] = role(&mut g, ts_empty);
        }
        if g.chance(30) {
            next.roles[0] = role(&mut g, 1);
        }
        if g.chance(30) {
            next.roles[1] = role(&mut g, 1);
        }
        if g.chance(5) {
            next.issued = issued(&mut g, now);
        }
        if g.chance(5) {
            next.expires = root_expires(&mut g, now, next.issued);
        }
        if g.chance(3) {
            next.domain = ident(&mut g, "exact.toolchain");
        }
        let mut p = root_payload(&next, pool);
        if g.chance(4) {
            mutate(&mut g, &mut p);
        }
        let mut doc = envelope(&p, &sigs(&mut g, pool, &p, &[&cur.roles[0], &next.roles[0]]));
        if g.chance(2) {
            damage(&mut g, &mut doc);
        }
        chain.push(doc);
        cur = next;
    }

    let tg_floor = g.pick(&[0u64, 0, 0, 0, 1, 2, 3, u64::MAX]);
    let seq = match g.below(20) {
        0 => tg_floor.wrapping_sub(1),
        1 | 2 => tg_floor,
        3 => 0,
        _ => tg_floor.wrapping_add(1),
    };
    let max_span = if auto { mtv } else { age.min(mtv) };
    let mut t_issued = issued(&mut g, now);
    let mut t_expires = match g.below(30) {
        0 => t_issued.saturating_add(max_span).saturating_add(1),
        1 => now,
        2 => now + 1,
        3 => t_issued,
        _ => t_issued.saturating_add(max_span.clamp(2, 5000)),
    };
    if g.chance(2) {
        // Past the validity policy and expired at once.
        t_issued = now.saturating_sub(max_span.saturating_add(50));
        t_expires = now;
    }
    let mut tp = format!(
        "exact-trust-v1:targets\ndomain {}\nchannel {}\nsequence {}\nissued_at {}\nexpires_at {}\ntarget {}\ncommit {}\nmanifest_sha256 {}\nmanifest_bytes {}",
        if g.chance(3) { ident(&mut g, "other") } else { dom.clone() },
        if g.chance(3) { ident(&mut g, "other") } else { chan.clone() },
        seq,
        t_issued,
        t_expires,
        ident(&mut g, "aarch64-apple-darwin"),
        ident(&mut g, "abc123"),
        hexs(&[seq as u8; 32]),
        g.pick(&[0u64, 1024, u64::MAX])
    );
    if g.chance(70) {
        let _ = write!(tp, "\ncore_sha256 {}", hexs(&[1; 32]));
    }
    if g.chance(70) {
        let _ = write!(tp, "\nqualification_sha256 {}", hexs(&[2; 32]));
    }
    if g.chance(6) {
        mutate(&mut g, &mut tp);
    }
    let mut targets = envelope(&tp, &sigs(&mut g, pool, &tp, &[&cur.roles[1]]));
    if g.chance(3) {
        damage(&mut g, &mut targets);
    }

    let ts_floor = g.pick(&[0u64, 0, 0, 3, 4, 5, u64::MAX]);
    let ts_seq = match g.below(20) {
        0 => ts_floor.wrapping_sub(1),
        1..=4 => ts_floor,
        5 => 0,
        _ => ts_floor.wrapping_add(1),
    };
    let s_issued = issued(&mut g, now);
    let s_expires = match g.below(30) {
        0 => s_issued.saturating_add(age).saturating_add(1),
        1 => now,
        2 => now + 1,
        3 => s_issued,
        _ => s_issued.saturating_add(age.clamp(2, 5000)),
    };
    let bound = if g.chance(4) {
        [7u8; 32]
    } else {
        sha256_bytes(&targets)
    };
    let mut sp = format!(
        "exact-trust-v1:timestamp\ndomain {}\nchannel {}\ntimestamp_seq {}\nissued_at {}\nexpires_at {}\ntargets_sequence {}\ntargets_sha256 {}",
        if g.chance(3) { ident(&mut g, "other") } else { dom.clone() },
        if g.chance(3) { ident(&mut g, "other") } else { chan.clone() },
        ts_seq,
        s_issued,
        s_expires,
        if g.chance(4) { seq.wrapping_add(1) } else { seq },
        hexs(&bound)
    );
    if g.chance(6) {
        mutate(&mut g, &mut sp);
    }
    let mut stamp = envelope(&sp, &sigs(&mut g, pool, &sp, &[&cur.roles[2]]));
    if g.chance(3) {
        damage(&mut g, &mut stamp);
    }
    let offered = if auto { !g.chance(3) } else { g.chance(20) };
    let stamp_opt: Option<&[u8]> = if offered { Some(&stamp) } else { None };

    let state = TrustState {
        domain: if g.chance(3) { ident(&mut g, "other") } else { dom.clone() },
        channel: if g.chance(3) { ident(&mut g, "other") } else { chan.clone() },
        root_version: match g.below(40) {
            0 => spec.version.wrapping_add(1),
            1 => 0,
            _ => spec.version,
        },
        root_bytes: installed,
        timestamp_seq_floor: ts_floor,
        timestamp_sha256: match g.below(4) {
            0 => Some(sha256_bytes(&stamp)),
            1 => Some([7; 32]),
            _ => None,
        },
        timestamp_floor_keys: epoch(&mut g, pool),
        targets_seq_floor: tg_floor,
        targets_sha256: match g.below(4) {
            0 => sha256_bytes(&targets),
            1 => [9; 32],
            _ => [0; 32],
        },
        time_floor: if g.chance(6) {
            g.pick(&[now + 300, now + 301, now + 302, u64::MAX])
        } else {
            g.pick(&[0u64, 0, base, now])
        },
    };
    let policy = VerifierPolicy {
        max_sig_checks_per_role: g.pick(&[16usize, 16, 16, 16, 16, 16, 16, 16, 0, 1, 2, 3, 15, 17, usize::MAX]),
    };
    let now_opt = match g.below(80) {
        0 => None,
        1 => Some(0),
        2 => Some(u64::MAX),
        3 => Some(base),
        _ => Some(now),
    };
    let chain_refs: Vec<&[u8]> = chain.iter().map(|c| c.as_slice()).collect();
    let mode = g.below(100);
    if dump {
        println!("set {index} mode {mode} real {is_real} now {now_opt:?} policy {policy:?}\nstate {state:?}");
        for doc in chain_refs.iter().chain([&targets[..], &stamp[..]].iter()) {
            println!("document:\n{}", String::from_utf8_lossy(doc));
        }
        println!("stamp offered {offered}");
    }
    let run = catch_unwind(AssertUnwindSafe(|| {
        if mode < 55 {
            let r = verify_update(&state, now_opt, &chain_refs, stamp_opt, &targets, &v, policy);
            let label = match &r {
                Ok(_) => "Ok".to_string(),
                Err(e) => name(&e.error),
            };
            return (format!("{r:?}"), label);
        }
        if mode < 60 {
            let r = verify_root_self_signature(&state.root_bytes, now_opt, &v, policy);
            let label = match &r {
                Ok(_) => "Ok".to_string(),
                Err(e) => name(e),
            };
            return (format!("{r:?}"), label);
        }
        let first = verify_root_chain(&state, now_opt, &chain_refs, &v, policy);
        let mut text = format!("{first:?}");
        let mut vr = match first {
            Ok(vr) => vr,
            Err(e) if mode < 90 => return (text, name(&e.error)),
            Err(_) => {
                // A caller-built root for a chain Rust refused.
                let keys = |r: &Role| RoleKeys {
                    threshold: r.threshold as u8,
                    keys: r
                        .keys
                        .iter()
                        .map(|&k| PublicKeyEntry {
                            key_id: pool[k].id.clone(),
                            public_key: pool[k].public,
                        })
                        .collect(),
                };
                VerifiedRoot {
                    next_state: state.clone(),
                    root: RootMetadata {
                        domain: cur.domain.clone(),
                        channel: cur.channel.clone(),
                        version: cur.version,
                        issued_at: cur.issued,
                        expires_at: cur.expires,
                        freshness: if auto {
                            FreshnessPolicy::Automated { max_age_secs: age }
                        } else {
                            FreshnessPolicy::SignedHead { max_age_secs: age }
                        },
                        max_targets_validity: cur.mtv,
                        root: keys(&cur.roles[0]),
                        targets: keys(&cur.roles[1]),
                        timestamp: keys(&cur.roles[2]),
                    },
                    rotated: false,
                    counts: Default::default(),
                }
            }
        };
        if mode >= 75 {
            edit(&mut g, pool, &mut vr, now);
        }
        let r = verify_release(&vr, now_opt, stamp_opt, &targets, &v, policy);
        let _ = write!(text, " {vr:?} {r:?}");
        let label = match &r {
            Ok(_) => "Ok".to_string(),
            Err(e) => name(e),
        };
        (text, label)
    }));
    let (mut text, label) = match run {
        Ok(done) => done,
        Err(payload) => (format!("PANIC {}", message(payload)), "Panic".to_string()),
    };
    let _ = write!(text, " calls {} trace {:016x}", v.calls.get(), v.trace.get());
    if dump {
        println!("result {text}");
    }
    (text, label)
}

#[test]
fn generated_metadata_sets() {
    std::panic::set_hook(Box::new(|_| {}));
    let sets: u64 = std::env::var("MANY_SETS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    if let Ok(which) = std::env::var("MANY_DUMP") {
        let (fake, real) = (pool(false), pool(true));
        one(which.parse().unwrap(), &fake, &real, true);
        return;
    }
    const BLOCK: u64 = 1000;
    let blocks = sets.div_ceil(BLOCK);
    let next = std::sync::atomic::AtomicU64::new(0);
    let rows = std::sync::Mutex::new(vec![String::new(); blocks as usize]);
    let tally = std::sync::Mutex::new(BTreeMap::<String, u64>::new());
    let each = std::env::var("MANY_EACH").is_ok();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let (fake, real) = (pool(false), pool(true));
                let mut local = BTreeMap::<String, u64>::new();
                loop {
                    let b = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if b >= blocks {
                        break;
                    }
                    let mut h = 0xcbf2_9ce4_8422_2325u64;
                    let mut row = String::new();
                    for i in b * BLOCK..((b + 1) * BLOCK).min(sets) {
                        let (text, label) = one(i, &fake, &real, false);
                        fnv(&mut h, text.as_bytes());
                        if each {
                            let _ = writeln!(row, "set {i} {h:016x} {label}");
                        }
                        *local.entry(label).or_default() += 1;
                    }
                    let _ = writeln!(row, "block {b} {h:016x}");
                    rows.lock().unwrap()[b as usize] = row;
                }
                let mut t = tally.lock().unwrap();
                for (k, n) in local {
                    *t.entry(k).or_default() += n;
                }
            });
        }
    });
    let mut out: String = rows.into_inner().unwrap().concat();
    let t = tally.into_inner().unwrap();
    let big_len = (1usize << 32) + 77;
    let mut big = vec![b'a'; big_len];
    big[..20].copy_from_slice(b"https://example.com/");
    big[(1usize << 30) + 18] = b'%';
    big[(1usize << 30) + 19] = b'2';
    big[(1usize << 30) + 20] = b'f';
    big[(2usize << 30) + 17] = b'%';
    big[(2usize << 30) + 18] = b'a';
    big[(2usize << 30) + 19] = b'F';
    let url_ok = valid_origin_url(std::str::from_utf8(&big).unwrap(), false);
    big[(2usize << 30) + 19] = b'g';
    let url_bad = valid_origin_url(std::str::from_utf8(&big).unwrap(), false);
    assert!(url_ok && !url_bad);
    let h_bytes = sha256_bytes(&big);
    let h_hex = sha256_hex(&big);
    assert_eq!(hexs(&h_bytes), h_hex);
    let kp_big = kp(77);
    let pub_big = pub_entry(&kp_big);
    let mut sig_big = [0u8; 64];
    sig_big.copy_from_slice(kp_big.sign(&big).as_ref());
    let ed_ok = RingEd25519Verifier.verify(&pub_big.public_key, &big, &sig_big);
    sig_big[63] ^= 1;
    let ed_bad = RingEd25519Verifier.verify(&pub_big.public_key, &big, &sig_big);
    assert!(ed_ok && !ed_bad);
    let parse_res = parse_root(&big);
    assert!(matches!(parse_res, Err(TrustError::Oversized { .. })));
    let _ = writeln!(
        out,
        "public 2^32+77 checks matched: url=({url_ok},{url_bad}) sha256={} ed=({ed_ok},{ed_bad}) parse={parse_res:?}",
        h_hex
    );
    let _ = writeln!(
        out,
        "{sets} generated metadata sets compared: {}",
        t.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
    );
    std::fs::write(std::env::var("MANY_OUT").unwrap(), out).unwrap();
}
