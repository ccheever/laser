fn b(s: &[u8]) -> String {
    let bytes: String = s.iter().map(|c| format!("\\x{c:02x}")).collect();
    format!("b\"{bytes}\"")
}
fn case(name: &str, expr: String) {
    println!("@export_abi\npub fn test_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n");
}
use exact_subtle_crypto::*;
fn main() {
    audit();
    aes();
    ed();
    p256_cases();
    rsa();
    errors();
    kdfs();
    for (i, (opening, k, v, n)) in [
        (false, 32, 8, 1),
        (false, 24, 12, 1),
        (true, 0, 0, 0),
        (false, 16, 12, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let op = if opening {
            aes_gcm_decrypt
        } else {
            aes_gcm_encrypt
        };
        let code = match op(&vec![0; k], &vec![0; v], b"", &vec![0; n]) {
            Ok(_) => 0,
            Err(CryptoError::InvalidKeyLength { .. }) => 2,
            Err(CryptoError::InvalidIvLength { .. }) => 3,
            Err(CryptoError::OperationFailed { .. }) if n < 16 => 1,
            x => panic!("{x:?}"),
        };
        case(
            &format!("sc_check{i}"),
            format!("sc_check(opening: {opening}, k: {k}, iv: {v}, n: {n})=={code}"),
        );
    }
}

fn start(name: &str) {
    println!(
        "@export_abi\npub fn test_sc_{name}() -> bool:\n  facets no_gc, fuel\n  var dst: FixedArray[u8,256]=fixed_new()"
    );
}
fn check(name: &str, expr: String, answer: Result<Vec<u8>, CryptoError>) {
    start(name);
    match answer {
        Ok(bytes) => println!(
            "  if {expr}!=0: return false\n  return sc_same(a: dst.as_slice().take({}),b: {})",
            bytes.len(),
            b(&bytes)
        ),
        Err(err) => {
            let code = match err {
                CryptoError::InvalidKeyLength { expected, .. } if expected.contains("HMAC") => 5,
                CryptoError::InvalidKeyLength { .. } => 2,
                CryptoError::InvalidIvLength { .. } => 3,
                CryptoError::OperationFailed { ref reason } if reason.starts_with("ciphertext") => {
                    1
                }
                CryptoError::OperationFailed { .. } => 4,
                CryptoError::InvalidParameters { ref reason } if reason.contains("iterations") => 6,
                CryptoError::InvalidParameters { ref reason } if reason.contains("PBKDF2") => 7,
                CryptoError::InvalidParameters { .. } => 8,
            };
            println!("  dst[0]=123\n  return {expr}=={code} and dst[0]==123");
        }
    }
}
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn aes() {
    let mut seed = 417u32;
    let mut random = |n| {
        (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect::<Vec<u8>>()
    };
    let iv = hex("cafebabefacedbaddecaf888");
    let mut cases = vec![
        (
            hex("feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308"),
            iv.clone(),
            hex("feedfacedeadbeeffeedfacedeadbeefabaddad2"),
            hex(
                "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
            ),
        ),
        (
            vec![0x11; 16],
            iv,
            b"hdr".to_vec(),
            b"hello exact3".to_vec(),
        ),
        (
            vec![0x42; 32],
            vec![0x24; 12],
            b"aad".to_vec(),
            b"payload".to_vec(),
        ),
        (
            vec![7; 32],
            vec![9; 12],
            b"aad".to_vec(),
            b"exact3".to_vec(),
        ),
        (vec![0x42; 32], vec![0; 8], vec![], b"x".to_vec()),
        (vec![0; 24], vec![0x24; 12], vec![], b"x".to_vec()),
    ];
    for n in [0, 15, 16, 17, 64] {
        cases.push((random(16), random(12), random(n), random(n)));
    }
    for (i, (key, iv, aad, msg)) in cases.into_iter().enumerate() {
        let call = |opening: bool, a: &[u8], m: &[u8]| {
            format!(
                "sc_gcm(opening: {opening},key: {},iv: {},aad: {},data: {},edit dst: dst.as_mut_slice())",
                b(&key),
                b(&iv),
                b(a),
                b(m)
            )
        };
        let r = aes_gcm_encrypt(&key, &iv, &aad, &msg);
        check(&format!("seal{i}"), call(false, &aad, &msg), r.clone());
        if let Ok(ct) = r {
            check(
                &format!("open{i}"),
                call(true, &aad, &ct),
                aes_gcm_decrypt(&key, &iv, &aad, &ct),
            );
            if i == 2 {
                check(
                    "aad",
                    call(true, b"aad2", &ct),
                    aes_gcm_decrypt(&key, &iv, b"aad2", &ct),
                );
                let mut bad = ct;
                bad[0] ^= 1;
                check(
                    "bad",
                    call(true, &aad, &bad),
                    aes_gcm_decrypt(&key, &iv, &aad, &bad),
                );
            }
        }
    }
}
fn kdfs() {
    use HashAlg::*;
    for (hash, h, len) in [(256, Sha256, 64), (384, Sha384, 128), (512, Sha512, 128)] {
        let key = vec![93; len];
        let data = vec![28; 111];
        check(
            &format!("macblock{hash}"),
            format!(
                "sc_hmac(hash: {hash},key: {},data: {},edit dst: dst.as_mut_slice())",
                b(&key),
                b(&data)
            ),
            hmac_sign(h, &key, &data),
        );
    }
    for (hash, h) in [(256, Sha256), (384, Sha384), (512, Sha512)] {
        let key = if hash == 256 {
            b"Jefe".to_vec()
        } else {
            vec![0x11; 139]
        };
        let data = b"what do ya want for nothing?";
        let mac = hmac_sign(h, &key, data).unwrap();
        let args = format!("hash: {hash},key: {},data: {}", b(&key), b(data));
        check(
            &format!("mac{hash}"),
            format!("sc_hmac({args},edit dst: dst.as_mut_slice())"),
            Ok(mac.clone()),
        );
        let mut forged = mac.clone();
        forged[0] ^= 128;
        for (i, tag) in [mac, forged].iter().enumerate() {
            case(
                &format!("sc_verify{hash}_{i}"),
                format!(
                    "sc_verify({args},tag: {})=={}",
                    b(tag),
                    (!hmac_verify(h, &key, data, tag).unwrap()) as u32
                ),
            );
        }
        let ikm = [0x0b; 22];
        let salt = hex("000102030405060708090a0b0c");
        let info = hex("f0f1f2f3f4f5f6f7f8f9");
        let n = if hash == 256 { 42 } else { 81 };
        for size in [n, 0, hash * 255 / 8 + 1] {
            check(
                &format!("hkdf{hash}_{size}"),
                format!(
                    "sc_derive(pbkdf: false,hash: {hash},key: {},salt: {},info: {},iterations: 0,amount: {size},edit dst: dst.as_mut_slice())",
                    b(&ikm),
                    b(&salt),
                    b(&info)
                ),
                hkdf_derive_bits(h, &ikm, &salt, &info, size),
            );
        }
        for (c, size) in [(1, 32), (0, 32), (2, 80), (1, 0)] {
            check(
                &format!("pb{hash}_{c}_{size}"),
                format!(
                    "sc_derive(pbkdf: true,hash: {hash},key: b\"password\",salt: b\"salt\",info: b\"\",iterations: {c},amount: {size},edit dst: dst.as_mut_slice())"
                ),
                pbkdf2_derive_bits(h, b"password", b"salt", c, size),
            );
        }
    }
    check(
        "empty",
        r#"sc_hmac(hash: 256,key: b"",data: b"",edit dst: dst.as_mut_slice())"#.into(),
        hmac_sign(Sha256, b"", b""),
    );
}

fn ed() {
    // Separate Pilot calls share Rust fixtures so each gets an independent fuel budget.
    for (i, (seed, msg)) in [
        ([0; 32], b"".as_slice()),
        ([7; 32], &[29; 80]),
        (
            hex("6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296")
                .try_into()
                .unwrap(),
            b"x",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let pair = Ed25519SeedKeyPair::from_seed(seed).unwrap();
        let public = pair.public_key_bytes();
        let sig = pair.sign(msg).unwrap();
        let packed = [seed.as_slice(), public].concat();
        check(
            &format!("seedpacked{i}"),
            format!(
                "sc_pair_new(ok: true,seed: {},edit pair: dst.as_mut_slice().take_mut(64))",
                b(&seed)
            ),
            Ok(packed.clone()),
        );
        check(
            &format!("edsignpacked{i}"),
            format!(
                "sc_pair_sign(pair: {},msg: {},edit dst: dst.as_mut_slice().take_mut(64))",
                b(&packed),
                b(msg)
            ),
            Ok(sig.to_vec()),
        );
        check(
            &format!("edsignexact{i}"),
            format!(
                "sc_ed_sign(seed: {},key: {},msg: {},edit dst: dst.as_mut_slice().take_mut(64))",
                b(&seed),
                b(public),
                b(msg)
            ),
            Ok(sig.to_vec()),
        );
        let mut bad = sig;
        bad[63] = 255;
        for (j, input) in [sig, bad].iter().enumerate() {
            case(
                &format!("sc_edverifyexact{i}_{j}"),
                format!(
                    "sc_ed_verify(key: {},msg: {},sig: {})=={}",
                    b(public),
                    b(msg),
                    b(input),
                    ed25519_verify(public, msg, input)
                ),
            );
        }
    }
    // Exercise bit 255 of the compressed point with the smallest possible loan.
    for i in 0u8..=255 {
        let seed = [i; 32];
        let pair = Ed25519SeedKeyPair::from_seed(seed).unwrap();
        if pair.public_key_bytes()[31] & 128 != 0 {
            check(
                "seedhigh",
                format!(
                    "sc_seed(ok: true,seed: {},edit dst: dst.as_mut_slice().take_mut(32))",
                    b(&seed)
                ),
                Ok(pair.public_key_bytes().to_vec()),
            );
            break;
        }
    }
    let other = [1; 32];
    check(
        "seed2",
        format!(
            "sc_seed(ok: true,seed: {},edit dst: dst.as_mut_slice())",
            b(&other)
        ),
        Ok(Ed25519SeedKeyPair::from_seed(other)
            .unwrap()
            .public_key_bytes()
            .to_vec()),
    );
    let seed: [u8; 32] = hex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
        .try_into()
        .unwrap();
    let pair = Ed25519SeedKeyPair::from_seed(seed).unwrap();
    let key = pair.public_key_bytes();
    let sig = pair.sign(b"").unwrap();
    check(
        "seed",
        format!(
            "sc_seed(ok: true,seed: {},edit dst: dst.as_mut_slice())",
            b(&seed)
        ),
        Ok(key.to_vec()),
    );
    check(
        "edsign",
        format!(
            "sc_ed_sign(seed: {},key: {},msg: b\"\",edit dst: dst.as_mut_slice())",
            b(&seed),
            b(key)
        ),
        Ok(sig.to_vec()),
    );
    for (i, msg) in [b"".as_slice(), b"tampered"].iter().enumerate() {
        case(
            &format!("sc_edverify{i}"),
            format!(
                "sc_ed_verify(key: {},msg: {},sig: {})=={}",
                b(key),
                b(msg),
                b(&sig),
                ed25519_verify(key, msg, &sig)
            ),
        );
    }
}

fn p256_cases() {
    let secret = [7u8; 32];
    let key = p256::ecdsa::SigningKey::from_slice(&secret).unwrap();
    let msg = b"exact3-p256";
    let sig = ecdsa_p256_sign(&secret, msg).unwrap();
    check(
        "psign",
        format!(
            "sc_p_sign(secret: {},msg: {},edit dst: dst.as_mut_slice())",
            b(&secret),
            b(msg)
        ),
        Ok(sig.to_vec()),
    );
    for (i, (compressed, m)) in [
        (false, msg.as_slice()),
        (false, b"exact3-tampered"),
        (true, msg),
    ]
    .into_iter()
    .enumerate()
    {
        let pk = key.verifying_key().to_sec1_point(compressed);
        case(
            &format!("sc_pverify{i}"),
            format!(
                "sc_p_verify(key: {},msg: {},sig: {})=={}",
                b(pk.as_bytes()),
                b(m),
                b(&sig),
                ecdsa_p256_verify(pk.as_bytes(), m, &sig)
            ),
        );
    }
    for n in [0, 16, 23, 24, 31, 32, 33] {
        let k = vec![1; n];
        let r = ecdsa_p256_sign(&k, b"");
        if let Ok(bytes) = r {
            check(
                &format!("scalar{n}"),
                format!(
                    "sc_p_sign(secret: {},msg: b\"\",edit dst: dst.as_mut_slice())",
                    b(&k)
                ),
                Ok(bytes.to_vec()),
            );
        } else {
            start(&format!("scalar{n}"));
            println!(
                "  return sc_p_sign(secret: {},msg: b\"\",edit dst: dst.as_mut_slice())==11",
                b(&k)
            );
        }
    }
}

fn rsa() {
    let key = include_bytes!("rsa.der");
    // Malformed encodings whose numerical verification could otherwise succeed.
    let mut trailing = *key;
    trailing[266] = 1;
    let mut large = *include_bytes!("pkcs.sig");
    let mut carry = 0u16;
    for j in (0..256).rev() {
        carry += u16::from(large[j]) + u16::from(key[9 + j]);
        large[j] = carry.to_le_bytes()[0];
        carry >>= 8;
    }
    assert_eq!(carry, 0);
    let mut short = trailing[..268].to_vec();
    short[3] -= 2;
    let mut em = [255u8; 256];
    em[..2].copy_from_slice(&[0, 1]);
    em[204..224].copy_from_slice(&hex("003031300d060960864801650304020105000420"));
    em[224..].copy_from_slice(&hex(
        "e46b320165eec91e6344fa10340d5b3208304d6cad29d0d5aed18466d1d9d80e",
    ));
    for (j, (pk, sig)) in [
        (trailing.as_slice(), include_bytes!("pkcs.sig")),
        (key.as_slice(), &large),
        (short.as_slice(), &em),
    ]
    .into_iter()
    .enumerate()
    {
        let accepted = rsa_verify_der(RsaVerifyScheme::Pkcs1v15Sha256, pk, b"msg", sig);
        assert!(!accepted);
        case(
            &format!("sc_rsa_bounds{j}"),
            format!(
                "sc_rsa(pss: false,key: {},msg: b\"msg\",sig: {})=={accepted}",
                b(pk),
                b(sig)
            ),
        );
    }
    for (i, scheme, sig) in [
        (0, RsaVerifyScheme::PssSha256, include_bytes!("pss.sig")),
        (
            1,
            RsaVerifyScheme::Pkcs1v15Sha256,
            include_bytes!("pkcs.sig"),
        ),
    ] {
        for (j, (pk, msg, s)) in [
            (b"not-der".as_slice(), b"msg".as_slice(), &[0u8; 256]),
            (key, b"msg", sig),
            (key, b"x", sig),
            (key, b"msg", &[255u8; 256]),
        ]
        .into_iter()
        .enumerate()
        {
            case(
                &format!("sc_rsa{i}_{j}"),
                format!(
                    "sc_rsa(pss: {},key: {},msg: {},sig: {})=={}",
                    i == 0,
                    b(pk),
                    b(msg),
                    b(s),
                    rsa_verify_der(scheme, pk, msg, s)
                ),
            );
        }
    }
}

fn errors() {
    let errors = [
        aes_gcm_encrypt(&[0; 24], &[0; 12], b"", b"x").unwrap_err(),
        aes_gcm_encrypt(&[0; 32], &[0; 8], b"", b"x").unwrap_err(),
        hkdf_derive_bits(HashAlg::Sha384, b"", b"", b"", 12241).unwrap_err(),
        aes_gcm_decrypt(&[], &[], b"", b"").unwrap_err(),
        pbkdf2_derive_bits(HashAlg::Sha512, b"", b"", 0, 0).unwrap_err(),
    ];
    for (i, err) in errors.iter().enumerate() {
        use CryptoError::*;
        let (code, got, expected, detail) = match err {
            InvalidKeyLength { expected, got } => (20, *got, 0, *expected),
            InvalidIvLength { expected, got } => (21, *got, *expected, ""),
            InvalidParameters { reason } => (22, 0, 0, reason.as_str()),
            OperationFailed { reason } => (23, 0, 0, reason.as_str()),
        };
        start(&format!("display{i}"));
        println!(
            "  let n=sc_error(code: {code},got: {got},expected: {expected},detail: {},edit dst: dst.as_mut_slice())\n  return sc_same(a: dst.as_slice().take(n),b: {})",
            b(detail.as_bytes()),
            b(err.to_string().as_bytes())
        );
        if i == 2 {
            start("hkdferror");
            println!(
                "  let n=sc_error(code: 8,got: 12241,expected: 384,detail: b\"\",edit dst: dst.as_mut_slice())\n  return sc_same(a: dst.as_slice().take(n),b: {})",
                b(detail.as_bytes())
            );
        }
    }
    start("rng");
    println!(
        "  dst[0]=77\n  return sc_seed(ok: false,seed: b\"\",edit dst: dst.as_mut_slice())==9 and dst[0]==77"
    );
}

fn audit() {
    // For one iteration RFC 8018 defines block i as HMAC(password, salt || INT(i)).
    for (j, offset) in [0_u64, (1 << 32) - 32, 1 << 32, (u32::MAX as u64 - 1) * 32]
        .into_iter()
        .enumerate()
    {
        let mut input = b"salt".to_vec();
        input.extend_from_slice(&((offset / 32 + 1) as u32).to_be_bytes());
        let answer = hmac_sign(HashAlg::Sha256, b"pw", &input).unwrap();
        start(&format!("window{j}"));
        println!(
            "  if sc_derive_at(pbkdf: true,hash: 256,key: b\"pw\",salt: b\"salt\",info: b\"\",iterations: 1,amount: 32,offset: {offset},edit dst: dst.as_mut_slice())!=0: return false\n  return dst.as_slice().eq_at(0,{})",
            b(&answer)
        );
    }
    let plain = [19; 35];
    let seal = aes_gcm_encrypt(&[1; 16], &[2; 12], b"a", &plain).unwrap();
    start("split");
    println!(
        "  var state: FixedArray[u64,3]=fixed_new()\n  let data: Slice[u8]={}\n  let cipher: Slice[u8]={}\n  let key: Slice[u8]={}\n  let iv: Slice[u8]={}",
        b(&plain),
        b(&seal),
        b(&[1; 16]),
        b(&[2; 12])
    );
    for (opening, src, dst) in [(false, "data", "cipher"), (true, "cipher", "data")] {
        println!(
            "  state[2]=0\n  if sc_gcm_part(opening: {opening},key:,iv:,aad: b\"a\",data: {src}.take(16),last: false,edit state: state.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(16))!=0: return false\n  if sc_gcm_part(opening: {opening},key:,iv:,aad: b\"a\",data: {src}.tail(16),last: true,edit state: state.as_mut_slice(),edit dst: dst.as_mut_slice().tail_mut(16))!=0: return false\n  if not sc_same(a: dst.as_slice().take({dst}.len),b: {dst}): return false"
        );
    }
    println!("  return true");

    let key = hex("057fafef2621ba93ad79d2ed3a614caf40cec3c2f41b37da6108e43beebf9efb21");
    let sig = hex(
        "843c2e1ed0349a9189b0ad33ab9c1419cfdc2d5860167074c6f2b38e7a2ff4403f5b909327c7ff2efa07fa7771f7f016850eabcaf624eb546562395d0f6690d8",
    );
    let mut scalar = [0x11; 32];
    scalar[31] = 1;
    assert_eq!(ecdsa_p256_sign(&scalar, b"audit").unwrap().as_slice(), sig);
    for (i, msg) in [b"audit".as_slice(), b"tampered"].into_iter().enumerate() {
        case(
            &format!("sc_compact{i}"),
            format!(
                "sc_p_verify(key: {},msg: {},sig: {})=={}",
                b(&key),
                b(msg),
                b(&sig),
                ecdsa_p256_verify(&key, msg, &sig)
            ),
        );
    }
    let mut invalid_tag = key.clone();
    invalid_tag[0] = 6;
    let mut invalid_x = vec![255; 33];
    invalid_x[0] = 5;
    scalar[31] = 4;
    let sk = p256::ecdsa::SigningKey::from_slice(&scalar).unwrap();
    let even = sk.verifying_key().to_sec1_point(true);
    assert_eq!(even.as_bytes()[0], 2);
    let even_sig = ecdsa_p256_sign(&scalar, b"audit").unwrap();
    let mut extra = sig.clone();
    // A redundant high zero in S preserves its value if the length guard is lost.
    extra.insert(32, 0);
    for (i, (pk, signature)) in [
        (key.as_slice(), &sig[..63]),
        (&key, &extra),
        (&invalid_tag, &sig),
        (&invalid_x, &sig),
        (even.as_bytes(), even_sig.as_slice()),
    ]
    .into_iter()
    .enumerate()
    {
        case(
            &format!("sc_pverify_edge{i}"),
            format!(
                "sc_p_verify(key: {},msg: b\"audit\",sig: {})=={}",
                b(pk),
                b(signature),
                ecdsa_p256_verify(pk, b"audit", signature)
            ),
        );
    }
    for (hash, alg) in [(384, HashAlg::Sha384), (512, HashAlg::Sha512)] {
        for len in [112, 113, 240] {
            let data = vec![28; len];
            check(
                &format!("macpad{hash}_{len}"),
                format!(
                    "sc_hmac(hash: {hash},key: b\"K\",data: {},edit dst: dst.as_mut_slice())",
                    b(&data)
                ),
                hmac_sign(alg, b"K", &data),
            );
        }
    }
    let bytes = aes_gcm_encrypt(&[0; 16], &[0; 12], b"", &[0; 4096]).unwrap();
    println!(
        "@export_abi\npub fn test_sc_counter256() -> bool:\n  facets no_gc, fuel\n  var data: FixedArray[u8,4096]=fixed_new()\n  var dst: FixedArray[u8,4112]=fixed_new()\n  if sc_gcm(opening: false,key: data.as_slice().take(16),iv: data.as_slice().take(12),aad: b\"\",data: data.as_slice(),edit dst: dst.as_mut_slice())!=0: return false\n  return sc_same(a: dst.as_slice(),b: {})",
        b(&bytes)
    );
    let e = CryptoError::InvalidIvLength {
        got: usize::MAX,
        expected: 12,
    };
    start("decimal20");
    println!(
        "  let n=sc_error(code: 21,got: 0xffffffffffffffff,expected: 12,detail: b\"\",edit dst: dst.as_mut_slice())\n  return sc_same(a: dst.as_slice().take(n),b: {})",
        b(e.to_string().as_bytes())
    );
}
