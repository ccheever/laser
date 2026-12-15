// For each tag check every prefix length through two bytes past an uncompressed key.
use exact_subtle_crypto::{ecdsa_p256_sign, ecdsa_p256_verify};
fn main() {
    for last in [1, 2, 3, 4] {
        let mut secret = [0x11; 32];
        secret[31] = last;
        let key = p256::ecdsa::SigningKey::from_slice(&secret).unwrap();
        let point = key.verifying_key().to_sec1_point(false);
        let mut input = [0; 67];
        input[..65].copy_from_slice(point.as_bytes());
        let signature = ecdsa_p256_sign(&secret, b"audit").unwrap();
        let mut count = 0;
        for tag in 0..=255 {
            input[0] = tag;
            for len in 0..=input.len() {
                let pk = &input[..len];
                if ecdsa_p256_verify(pk, b"audit", &signature) {
                    println!("{last} {tag} {len}");
                }
                assert!(!ecdsa_p256_verify(pk, b"tampered", &signature));
                count += 2;
            }
        }
        println!("{last} checked {count}");
    }
}
