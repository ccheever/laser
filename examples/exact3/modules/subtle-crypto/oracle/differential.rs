mod audit_port;
mod sample;
use audit_port as k;
use exact_subtle_crypto as r;
fn main() {
    let mut x: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let pair = r::Ed25519SeedKeyPair::from_seed([7; 32]).unwrap();
    let valid = pair.sign(b"msg").unwrap();
    let mut bytes = [0; 256];
    let mut count = 0;
    for i in 0..1_000_000usize {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        for (j, b) in bytes.chunks_exact_mut(8).enumerate() {
            b.copy_from_slice(&(x as u64).rotate_left(j as u32).to_le_bytes())
        }
        bytes[0] = i as u8;
        let msg = &bytes[128..128 + (x >> 16) % 129];
        let key = &bytes[..[0, 15, 16, 24, 32, 33][x % 6]];
        let iv = &bytes[40..40 + [11, 12, 12, 13][(x >> 7) % 4]];
        let aad = &bytes[56..56 + (x >> 9) % 40];
        macro_rules! check {($label:literal,$binding:literal,$fun:ident,$($arg:expr),+)=>{{
            let expected=r::$fun($($arg),+).map_err(|e|e.to_string());
            let actual=k::$fun($($arg),+).map_err(|e|e.to_string());
            assert_eq!(expected,actual,"{} {i} {x} {:?}",stringify!($fun),($($arg),+));
            sample::probe(i,$label,$binding,&expected,||k::$fun($($arg),+).map_err(|e|e.to_string()));
            expected
        }}}
        let sealed = check!("encrypt", "sc_gcm", aes_gcm_encrypt, key, iv, aad, msg);
        let mut data = sealed.unwrap_or_else(|_| msg.to_vec());
        if !data.is_empty() && x & 64 != 0 {
            data[0] ^= 1;
        }
        if i % 11 == 0 {
            data.truncate(i % 17)
        }
        let _ = check!("decrypt", "sc_gcm", aes_gcm_decrypt, key, iv, aad, &data);
        let idx = (x >> 3) % 3;
        let rh = [r::HashAlg::Sha256, r::HashAlg::Sha384, r::HashAlg::Sha512][idx];
        let kh = [k::HashAlg::Sha256, k::HashAlg::Sha384, k::HashAlg::Sha512][idx];
        macro_rules! keyed {($label:literal,$binding:literal,$fun:ident,$($arg:expr),+)=>{{
            let expected=r::$fun(rh,$($arg),+).map_err(|e|e.to_string());
            let actual=k::$fun(kh,$($arg),+).map_err(|e|e.to_string());
            assert_eq!(expected,actual,"{} {i} {x} {idx} {:?}",stringify!($fun),($($arg),+));
            sample::probe(i,$label,$binding,&expected,||k::$fun(kh,$($arg),+).map_err(|e|e.to_string()));
            expected
        }}}
        let mut tag = keyed!("sign", "sc_hmac", hmac_sign, key, msg).unwrap_or_default();
        if i % 3 == 1 && !tag.is_empty() {
            tag[0] ^= 1;
        }
        if i % 3 == 2 {
            tag.truncate(x % 65);
        }
        let _ = keyed!("verify", "sc_verify", hmac_verify, key, msg, &tag);
        let n = (x >> 8) % 35;
        let _ = keyed!("hkdf", "sc_derive", hkdf_derive_bits, key, iv, aad, n);
        let _ = keyed!(
            "pbkdf",
            "sc_derive",
            pbkdf2_derive_bits,
            key,
            iv,
            (x % 3) as u32,
            n
        );
        let scalar = &bytes[..if i % 4096 == 0 {
            32
        } else {
            let l = x % 65;
            l + usize::from(l >= 32)
        }];
        let _ = check!("p_sign", "sc_p_sign", ecdsa_p256_sign, scalar, msg);
        let pk = &bytes[..(x >> 10) % 68];
        let sig = &bytes[72..72 + if i % 3 == 0 { 64 } else { x % 68 }];
        let (ek, em, es) = if i % 4096 == 0 {
            (
                pair.public_key_bytes().as_slice(),
                b"msg".as_slice(),
                valid.as_slice(),
            )
        } else {
            (pk, msg, sig)
        };
        let expected = r::ed25519_verify(ek, em, es);
        assert_eq!(
            expected,
            k::ed25519_verify(ek, em, es),
            "ed {i} {x} {ek:?} {em:?} {es:?}"
        );
        sample::probe(i, "ed_verify", "sc_ed_verify", &expected, || {
            k::ed25519_verify(ek, em, es)
        });
        let expected = r::ecdsa_p256_verify(pk, msg, sig);
        assert_eq!(
            expected,
            k::ecdsa_p256_verify(pk, msg, sig),
            "p {i} {x} {pk:?} {msg:?} {sig:?}"
        );
        sample::probe(i, "p_verify", "sc_p_verify", &expected, || {
            k::ecdsa_p256_verify(pk, msg, sig)
        });
        let mut der = *include_bytes!("rsa.der");
        let j = [0, 1, 2, 3, 4, 5, 6, 7, 8, 265, 266, 267][x % 12];
        if i % 4096 != 0 {
            der[j] = i as u8;
        }
        let d = if i % 5 == 1 {
            &der[..x % der.len()]
        } else {
            &der[..]
        };
        let (rs, ks, signature) = if x & 1 == 0 {
            (
                r::RsaVerifyScheme::PssSha256,
                k::RsaVerifyScheme::PssSha256,
                include_bytes!("pss.sig"),
            )
        } else {
            (
                r::RsaVerifyScheme::Pkcs1v15Sha256,
                k::RsaVerifyScheme::Pkcs1v15Sha256,
                include_bytes!("pkcs.sig"),
            )
        };
        let m = if i % 4096 == 0 { b"msg" } else { msg };
        let expected = r::rsa_verify_der(rs, d, m, signature);
        assert_eq!(
            expected,
            k::rsa_verify_der(ks, d, m, signature),
            "rsa {i} {x} {d:?} {m:?}"
        );
        sample::probe(i, "rsa", "sc_rsa", &expected, || {
            k::rsa_verify_der(ks, d, m, signature)
        });
        count += 1;
    }
    sample::report();
    for label in [
        "encrypt",
        "decrypt",
        "sign",
        "verify",
        "hkdf",
        "pbkdf",
        "ed_verify",
        "p_sign",
        "p_verify",
        "rsa",
    ] {
        println!("{label} {count}")
    }
}
