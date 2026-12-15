use super::{driver, fixture, json, row, OriginCheckpoint, Refusal, Result};
use exact_toolchain::{
    release::signature_hex as hex,
    trust_publish::{format_checkpoint_payload, parse_checkpoint_with_header},
};
use exact_trust::{FreshnessPolicy, PublicKeyEntry, RingEd25519Verifier, RoleKeys, RootMetadata};
use ring::signature::{Ed25519KeyPair, KeyPair};
const CHECKPOINT_HEADER: &str = super::HEADER;
include!("reference.rs");

fn signer(i: u8) -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[i; 32]).unwrap()
}
fn entry(k: &Ed25519KeyPair) -> PublicKeyEntry {
    let public_key = k.public_key().as_ref().try_into().unwrap();
    PublicKeyEntry {
        key_id: exact_trust::key_id(&public_key),
        public_key,
    }
}
fn signature(k: &Ed25519KeyPair, msg: &[u8]) -> (String, [u8; 64]) {
    (entry(k).key_id, k.sign(msg).as_ref().try_into().unwrap())
}

fn compare(role: &RoleKeys, payload: &[u8], sigs: &[(String, [u8; 64])], emit: bool) -> bool {
    let expected = verify_role_threshold_raw(role, payload, sigs);
    assert_eq!(driver::threshold(role, payload, sigs), expected);
    if emit {
        println!(
            "{}",
            json!([
                "role",
                [hex(&driver::keys(role)), role.threshold, hex(payload)],
                hex(&driver::rows(sigs)),
                expected
            ])
        );
    }
    expected
}

pub fn origin(root: &RootMetadata, digest: [u8; 32], bytes: &[u8]) {
    let result = match (
        verify_origin_checkpoint(root, digest, bytes),
        driver::verify(root, digest, bytes),
    ) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a, b);
            row(&a)
        }
        (Err(a), Err(b)) => {
            assert_eq!(
                (a.code, &a.reason, &a.remedy),
                (b.code, &b.reason, &b.remedy)
            );
            assert_eq!(a.code, "toolchain.trust-refused");
            assert_eq!(a.remedy, None);
            json!(a.reason)
        }
        pair => panic!("origin mismatch: {pair:?}"),
    };
    let auto = matches!(root.freshness, FreshnessPolicy::Automated { .. });
    println!(
        "{}",
        json!([
            "origin",
            [
                root.domain,
                root.channel,
                root.version,
                hex(&digest),
                auto,
                hex(&driver::keys(&root.targets)),
                root.targets.threshold
            ],
            hex(bytes),
            result
        ])
    );
}

pub fn fixed() {
    let (a, b, c) = (signer(11), signer(19), signer(23));
    let (ka, kb, kc) = (entry(&a), entry(&b), entry(&c));
    let cp = fixture();
    let keys = RoleKeys {
        threshold: 2,
        keys: vec![ka.clone(), kb.clone()],
    };
    let mut root = RootMetadata {
        domain: cp.domain.clone(),
        channel: cp.channel.clone(),
        version: cp.root_version,
        issued_at: 0,
        expires_at: 1000,
        freshness: FreshnessPolicy::Automated { max_age_secs: 100 },
        max_targets_validity: 100,
        root: keys.clone(),
        targets: keys.clone(),
        timestamp: keys.clone(),
    };
    let digest = cp.root_sha256;
    let p = format_checkpoint_payload(CHECKPOINT_HEADER, &cp);
    let msg = p.as_bytes();
    let (sa, sb, sc) = (signature(&a, msg), signature(&b, msg), signature(&c, msg));
    let bad = signature(&a, b"other");
    let envelope = |sigs: &[(String, [u8; 64])]| {
        let mut v = format!("{p}\n---\n");
        for (kid, sig) in sigs {
            v += &format!("sig {kid} {}\n", hex(sig));
        }
        v.into_bytes()
    };
    let valid = vec![sa.clone(), sb.clone()];
    let bytes = envelope(&valid);
    let mut full = (0..14)
        .map(|i| (ka.key_id.clone(), [i; 64]))
        .collect::<Vec<_>>();
    full.extend(valid.clone());
    for list in [
        valid.clone(),
        vec![sa.clone()],
        vec![sa.clone(), sa.clone()],
        vec![sa.clone(), sc.clone()],
        vec![bad.clone(), sb.clone(), sa.clone()],
        vec![bad.clone(), bad.clone(), sb.clone(), sa.clone()],
        vec![sc.clone(), sb.clone(), sa.clone()],
        vec![sb.clone(), sa.clone(), bad.clone()],
        full,
        vec![],
    ] {
        compare(&keys, msg, &list, true);
        origin(&root, digest, &envelope(&list));
    }
    for role in [
        RoleKeys {
            threshold: 0,
            keys: vec![],
        },
        RoleKeys {
            threshold: 0,
            keys: vec![ka.clone()],
        },
        RoleKeys {
            threshold: 1,
            keys: vec![kb.clone()],
        },
        RoleKeys {
            threshold: 3,
            keys: vec![ka.clone(), kb.clone(), kc.clone()],
        },
        RoleKeys {
            threshold: 2,
            keys: vec![ka.clone(), ka.clone()],
        },
        RoleKeys {
            threshold: 2,
            keys: vec![
                PublicKeyEntry {
                    key_id: ka.key_id.clone(),
                    public_key: kb.public_key,
                },
                ka.clone(),
                kb.clone(),
            ],
        },
        RoleKeys {
            threshold: 2,
            keys: vec![
                PublicKeyEntry {
                    key_id: "short".into(),
                    public_key: kb.public_key,
                },
                kb.clone(),
                ka.clone(),
            ],
        },
        RoleKeys {
            threshold: 2,
            keys: vec![
                PublicKeyEntry {
                    key_id: ka.key_id.to_uppercase(),
                    public_key: ka.public_key,
                },
                kb.clone(),
            ],
        },
        RoleKeys {
            threshold: 2,
            keys: vec![kc.clone(); 17]
                .into_iter()
                .chain(keys.keys.clone())
                .collect(),
        },
    ] {
        compare(&role, msg, &valid, true);
        origin(
            &RootMetadata {
                targets: role,
                ..root.clone()
            },
            digest,
            &bytes,
        );
    }
    for bad in ["", "a", "alph", "alphax", "alpha ", "Alpha"] {
        origin(
            &RootMetadata {
                domain: bad.into(),
                ..root.clone()
            },
            digest,
            &bytes,
        );
    }
    for bad in ["", "s", "stabl", "stablex", "beta"] {
        origin(
            &RootMetadata {
                channel: bad.into(),
                ..root.clone()
            },
            digest,
            &bytes,
        );
    }
    origin(
        &RootMetadata {
            version: cp.root_version + 1,
            ..root.clone()
        },
        digest,
        &bytes,
    );
    for i in [0, 31] {
        let mut d = digest;
        d[i] ^= 1;
        origin(&root, d, &bytes);
    }
    origin(&root, digest, &bytes[..10]);
    origin(&root, digest, &[255]);
    origin(&root, digest, &bytes[..bytes.len() - 2]);
    origin(&root, digest, &envelope(&[bad]));
    let mut cp = cp;
    cp.timestamp_sha256 = None;
    let other = format_checkpoint_payload(CHECKPOINT_HEADER, &cp);
    let mut doc = format!("{other}\n---\n");
    for k in [&a, &b] {
        let (id, sig) = signature(k, other.as_bytes());
        doc += &format!("sig {id} {}\n", hex(&sig));
    }
    origin(&root, digest, doc.as_bytes());
    root.freshness = FreshnessPolicy::SignedHead { max_age_secs: 100 };
    origin(&root, digest, &bytes);
    origin(&root, digest, doc.as_bytes());
    origin(&root, [0; 32], &bytes);
}

pub fn generated() {
    let a = signer(19);
    let key = entry(&a);
    let seed = 0x7369676e74687201u64;
    let mut state = seed;
    let msg = b"origin";
    let signed = signature(&a, msg);
    let mut ok = 0;
    let mut role = RoleKeys {
        threshold: 1,
        keys: vec![key.clone()],
    };
    for i in 0..1_000_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let mut sig = signed.clone();
        role.threshold = 1;
        match i % 1000 {
            0 => (),
            1 => sig.1[state as usize % 64] ^= 1,
            2 => role.threshold = 2,
            _ => {
                sig.0 = hex(&[state.to_le_bytes(); 4].concat());
                if i % 2 == 1 {
                    sig.1[..8].copy_from_slice(&state.to_le_bytes());
                }
            }
        }
        ok += compare(&role, msg, &[sig], false) as usize;
    }
    assert_eq!(ok, 1000);
    println!(
        "{}",
        json!({"kind":"role","seed":seed,"ok":ok,"refused":1_000_000-ok})
    );
}
