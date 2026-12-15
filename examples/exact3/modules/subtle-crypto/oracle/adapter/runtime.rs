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
