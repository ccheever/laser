use super::*;

#[test]
fn seed_and_status() {
    let pair = Ed25519SeedKeyPair::generate().unwrap();
    assert_eq!(format!("{pair:?}"), "Ed25519SeedKeyPair { public_len: 32 }");
    let sig = pair.sign(b"input").unwrap();
    assert!(ed25519_verify(pair.public_key_bytes(), b"input", &sig));
    assert_eq!(
        Ed25519SeedKeyPair::finish([0; 32], false)
            .unwrap_err()
            .to_string(),
        "crypto operation failed: OS CSPRNG failed for Ed25519 generation"
    );
    assert_eq!(
        pbkdf2_derive_bits(HashAlg::Sha256, b"", b"", 1, usize::MAX)
            .unwrap_err()
            .to_string(),
        "crypto operation failed: insufficient output storage"
    );
    assert!(matches!(
        pbkdf2_derive_bits(HashAlg::Sha384, b"", b"", 0, usize::MAX),
        Err(CryptoError::InvalidParameters { .. })
    ));
}

#[test]
fn rsa_schemes() {
    let der = include_bytes!("../examples/rsa.der");
    for (scheme, sig) in [
        (
            RsaVerifyScheme::PssSha256,
            include_bytes!("../examples/pss.sig"),
        ),
        (
            RsaVerifyScheme::Pkcs1v15Sha256,
            include_bytes!("../examples/pkcs.sig"),
        ),
    ] {
        assert!(rsa_verify_der(scheme, der, b"msg", sig));
        assert!(!rsa_verify_der(scheme, der, b"msg!", sig));
    }
}

#[test]
fn full_seed_traces() {
    for (seed, msg) in [([0; 32], b"".as_slice()), ([7; 32], b"x")] {
        let pair = Ed25519SeedKeyPair::from_seed(seed).unwrap();
        let mut key = [0; 32];
        assert_eq!(k::sc_seed(true, &seed, &mut key).unwrap(), 0);
        assert_eq!(pair.public_key_bytes(), &key);
        let mut sig = [0; 64];
        assert_eq!(k::sc_ed_sign(&seed, &key, msg, &mut sig).unwrap(), 0);
        assert_eq!(pair.sign(msg).unwrap(), sig);
        assert!(ed25519_verify(&key, msg, &sig));
        sig[63] = 255;
        assert!(!ed25519_verify(&key, msg, &sig));
    }
}

#[test]
fn split_loans() {
    let data = [42; 57];
    let key = [9; 16];
    let iv = [2; 12];
    let mut sealed = aes_gcm_encrypt(&key, &iv, b"aad", &data).unwrap();
    assert_eq!(gcm(false, &key, &iv, b"aad", &data, 16).unwrap(), sealed);
    assert_eq!(gcm(true, &key, &iv, b"aad", &sealed, 16).unwrap(), data);
    sealed[0] ^= 1;
    assert!(gcm(true, &key, &iv, b"aad", &sealed, 16).is_err());
    let actual = pbkdf2_derive_bits(HashAlg::Sha384, b"k", b"s", 1, WINDOW + 7).unwrap();
    let mut expected = vec![0; actual.len()];
    assert_eq!(
        k::sc_derive(
            true,
            384,
            b"k",
            b"s",
            b"",
            1,
            actual.len() as u64,
            &mut expected
        )
        .unwrap(),
        0
    );
    assert_eq!(actual, expected);
}
