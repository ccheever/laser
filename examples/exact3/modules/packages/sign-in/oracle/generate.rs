fn generate<'a>(
    i: usize,
    x: u64,
    name: &'a str,
    state: &mut ReducerState,
    v: Value,
    t: Target,
) -> (u32, &'a str, Value) {
    let provider = if x & 2 == 0 {
        SignInProvider::Google
    } else {
        SignInProvider::Apple
    };
    let mut out = [0; 1024];
    let a = k::si_assertion(provider as u32, name.as_bytes(), name.as_bytes(), &mut out).unwrap();
    let json = json!({"identityToken":name,"userId":name,"provider":provider});
    assert_eq!(
        &out[..a as usize],
        json.to_string().as_bytes(),
        "case {i} {name:?}"
    );
    let mut digest = [0; 64];
    let raw =
        "x".repeat([0, 15, 16, 55, 56, 255, 256, 257, i % 270][i % 9].saturating_sub(name.len()));
    let nonce = if i % 3 == 0 { raw } else { raw + name };
    let expected = hash_nonce_sha256_hex(&nonce);
    let status = k::si_hash_nonce_sha256_hex(nonce.as_bytes(), &mut digest).unwrap();
    match &expected {
        Ok(s) => {
            assert_eq!(status, 0);
            assert_eq!(&digest, s.as_bytes())
        }
        Err(SignInError::InvalidNonce) => assert_eq!(status, 3),
        _ => unreachable!(),
    }
    let grants = [name.to_owned()].into();
    let client = match i % 4 {
        0 => "",
        1 => "other",
        _ => name,
    };
    let f = [
        u32::try_from(name.len()).unwrap().to_le_bytes().as_slice(),
        name.as_bytes(),
    ]
    .concat();
    let auth = authorize_request(provider, t, client, &nonce, &grants);
    let actual = k::si_authorize_request(
        provider as u32,
        t as u32,
        client.as_bytes(),
        nonce.as_bytes(),
        &f,
        &mut digest,
    )
    .unwrap();
    let code = match auth {
        Ok(s) => {
            assert_eq!(s.as_bytes(), &digest);
            0
        }
        Err(SignInError::UnsupportedOnTarget(_)) => 1,
        Err(SignInError::ClientIdGrantDenied { .. }) => 2,
        Err(SignInError::InvalidNonce) => 3,
        _ => unreachable!(),
    };
    assert_eq!(actual, code, "case {i} {nonce:?} {client:?}");
    let mut fold = k::SiGrant::default();
    let split = i % 9;
    for candidate in ["", name] {
        let mut matched = false;
        for first in [true, false] {
            let [a, b] = [client, candidate].map(|s| {
                let (a, b) = s.as_bytes().split_at(split.min(s.len()));
                if first {
                    a
                } else {
                    b
                }
            });
            matched = k::si_grant_part(&mut fold, a, b, first, !first).unwrap();
        }
        if matched {
            break;
        }
    }
    assert_eq!(
        fold.found == 1,
        !client.is_empty() && grants.contains(client)
    );
    let mut result = [0; 64];
    assert_eq!(
        k::si_login(
            provider as u32,
            t as u32,
            fold,
            nonce.as_bytes(),
            &mut result
        )
        .unwrap(),
        code
    );
    if code == 0 {
        assert_eq!(result, digest)
    }
    let token = if x & 1 == 0 {
        expected.unwrap_or_default()
    } else {
        name.to_owned()
    };
    let assertion = SignInAssertion {
        provider,
        identity_token: String::new(),
        authorization_code: None,
        user_id: name.to_owned(),
        hashed_nonce: token,
    };
    let code = match verify_assertion_nonce(&nonce, &assertion) {
        Ok(()) => 0,
        Err(SignInError::InvalidNonce) => 3,
        Err(SignInError::NonceMismatch) => 4,
        _ => unreachable!(),
    };
    assert_eq!(
        k::si_verify_assertion_nonce(nonce.as_bytes(), assertion.hashed_nonce.as_bytes()).unwrap(),
        code,
        "case {i} {nonce:?}"
    );
    state.durable = json!({"a":name,"appleState":v,"z":x});
    (
        1,
        [
            "signInWithApple",
            "getAppleCredentialState",
            "signInWithGoogle",
            name,
        ][i % 4],
        v,
    )
}

use k::{si_store, SiCursor};
fn dispatch(store: &mut Revocations, user: &str) -> u32 {
    let (words, key) = store.loan(user);
    k::si_dispatch(2, false, words, key).unwrap()
}
use std::collections::BTreeSet;

fn native_regression() -> Value {
    let mut cursor = SiCursor::default();
    for (cap, len) in [(7, 0), (8, 65537)] {
        assert!(matches!(
            si_store(
                &mut cursor,
                0,
                cap,
                len as u64,
                0,
                0,
                0,
                &mut [],
                &mut [],
                &vec![0; len]
            ),
            Err(k::LaserError::ContractViolation)
        ));
        assert_eq!(cursor.phase, 0);
    }
    let mut users = Revocations::default();
    let lengths = [127, 128, 129, 200, 255, 256, 300, 70_000];
    for n in lengths {
        let key = "u".repeat(n);
        users.edit(1, &key);
        assert_eq!(dispatch(&mut users, &key), 3);
        assert_eq!(dispatch(&mut users, &key[..n - 1]), 2);
        users.edit(2, &key);
        assert_eq!(dispatch(&mut users, &key), 2);
    }
    let mut split = Revocations {
        page_limit: 40,
        ..Default::default()
    };
    for i in 0..128 {
        split.edit(1, &format!("{i:04}"));
    }
    assert!(split.pages.len() > 1);
    let pages = split.pages.len();
    for i in 0..128 {
        split.edit(1, &format!("{i:04}"));
        if i % 2 == 0 {
            split.edit(2, &format!("{i:04}"));
        }
    }
    for i in 0..128 {
        assert_eq!(dispatch(&mut split, &format!("{i:04}")), 2 + i % 2);
    }
    let a = "a".repeat(3 * KEY_CHUNK);
    let b = format!("{}b", &a[..a.len() - 1]);
    split.edit(1, &a);
    assert_eq!(dispatch(&mut split, &b), 2);
    split.edit(1, &b);
    split.edit(2, &a);
    assert_eq!(dispatch(&mut split, &b), 3);
    split.edit(3, "");
    assert_eq!(dispatch(&mut split, &b), 2);
    let mut seed = 0x51a0beefu64;
    let mut set = BTreeSet::new();
    let mut keys = vec![
        String::new(),
        "a".into(),
        "ab".into(),
        "a\0b".into(),
        "🍏".into(),
    ];
    for i in 0..1024 {
        keys.push(text(&mut seed, i));
    }
    for _ in 0..1_000_000 {
        let key = &keys[sample(&mut seed) as usize % keys.len()];
        match sample(&mut seed) % 1024 {
            0 => {
                set.clear();
                users.edit(3, "");
            }
            1..=340 => {
                set.insert(key);
                users.edit(1, key);
            }
            341..=680 => {
                set.remove(key);
                users.edit(2, key);
            }
            _ => {}
        }
        for probe in [key, &keys[sample(&mut seed) as usize % keys.len()]] {
            let member = set.contains(probe);
            assert_eq!(
                u32::from(users.find(probe.as_bytes()).is_some()),
                u32::from(member)
            );
            assert_eq!(dispatch(&mut users, probe), if member { 3 } else { 2 });
        }
    }
    let mut scale = vec![];
    for n in [1_000, 10_000, 40_000] {
        let mut words = Revocations::default();
        let ids: Vec<_> = (0..n).map(|i| format!("user-{i:012}")).collect();
        let start = std::time::Instant::now();
        for id in &ids {
            words.edit(1, id);
        }
        let elapsed = start.elapsed().as_nanos();
        for id in &ids {
            assert_eq!(dispatch(&mut words, id), 3);
        }
        let mut reference = BTreeSet::new();
        let start = std::time::Instant::now();
        for id in &ids {
            reference.insert(id.clone());
        }
        let rust_ns = start.elapsed().as_nanos();
        assert_eq!(reference.len(), n);
        let used: usize = words.pages.iter().map(|p| p[0] as usize).sum();
        assert!(used <= 8 * n + 80);
        scale.push(json!({"ids":n,"used_words":used,"k_ns":elapsed,"rust_ns":rust_ns}));
    }
    json!({"ops":1_000_000,"split_pages":pages,"long_ids":lengths,"scale":scale})
}
