// Scratch integration tests only. Arm after setup and consume exactly one
// successful ABI return on the current test thread.
use super::*;
std::thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
pub fn hit(name: &'static str) -> bool {
    WATCH.with(|w| {
        if w.get() != Some(name) {
            return false;
        }
        w.set(None);
        true
    })
}
fn probe<T: std::fmt::Debug + PartialEq>(name: &'static str, run: impl Fn(&dyn Fn()) -> T) {
    let ordinary = run(&|| {});
    let changed = run(&|| WATCH.with(|w| w.set(Some(name))));
    assert!(WATCH.with(|w| w.get().is_none()), "missing K call {}", name);
    assert_ne!(ordinary, changed, "ignored K result {}", name);
}
macro_rules! check {
    ($test:ident,$name:literal,$expr:expr) => {
        #[test]
        fn $test() {
            probe($name, |arm| {
                arm();
                $expr
            })
        }
    };
}
use HashAlg::Sha256;
fn pair() -> Ed25519SeedKeyPair {
    Ed25519SeedKeyPair::from_seed([3; 32]).unwrap()
}
check!(
    display,
    "sc_error",
    CryptoError::OperationFailed { reason: "x".into() }.to_string()
);
check!(
    encrypt,
    "sc_gcm",
    aes_gcm_encrypt(&[1; 16], &[2; 12], b"", b"")
);
check!(
    decrypt,
    "sc_gcm",
    aes_gcm_decrypt(&[1; 16], &[2; 12], b"", &[0; 16])
);
check!(sign, "sc_hmac", hmac_sign(Sha256, b"k", b"x"));
check!(
    verify,
    "sc_verify",
    hmac_verify(Sha256, b"k", b"x", &[0; 32])
);
check!(
    hkdf,
    "sc_derive",
    hkdf_derive_bits(Sha256, b"k", b"s", b"", 1)
);
check!(
    pbkdf,
    "sc_derive",
    pbkdf2_derive_bits(Sha256, b"k", b"s", 1, 1)
);
check!(
    generate,
    "sc_pair_new",
    Ed25519SeedKeyPair::generate().is_ok()
);
check!(
    seed,
    "sc_pair_new",
    Ed25519SeedKeyPair::from_seed([3; 32]).is_ok()
);
check!(public, "sc_pair_public", *pair().public_key_bytes());
check!(ed_sign, "sc_pair_sign", pair().sign(b"x"));
check!(debug, "sc_pair_debug", format!("{:?}", pair()));
check!(
    ed_verify,
    "sc_ed_verify",
    ed25519_verify(&[1; 32], b"x", &[0; 64])
);
check!(p_sign, "sc_p_sign", ecdsa_p256_sign(&[1; 32], b"x"));
check!(
    p_verify,
    "sc_p_verify",
    ecdsa_p256_verify(&[1; 33], b"x", &[0; 64])
);
check!(
    rsa,
    "sc_rsa",
    rsa_verify_der(RsaVerifyScheme::PssSha256, b"", b"x", b"")
);
