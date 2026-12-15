# Subtle crypto

Experimental arithmetic for comparison only. No side-channel or production security claim.

| Rust item | K interface | Owner |
|---|---|---|
| HashAlg | sc_size | K selects SHA-256, SHA-384 or SHA-512 |
| CryptoError, Display, Error | sc_error and status codes | K chooses the error and message. The caller owns the resulting text. |
| aes_gcm_encrypt, aes_gcm_decrypt | sc_gcm | K owns key expansion, counter mode, GHASH, authentication and release of plaintext |
| hmac_sign, hmac_verify | sc_hmac, sc_verify | K owns SHA-2 state, padding, tag and comparison |
| hkdf_derive_bits, pbkdf2_derive_bits | sc_derive | K checks lengths and iteration counts, derives and copies blocks |
| Ed25519SeedKeyPair, generate, from_seed, public_key_bytes, sign | sc_seed, sc_ed_sign | OS supplies random bytes. K derives and signs. Caller retains the opaque seed and public bytes. |
| ed25519_verify | sc_ed_verify | K checks lengths and the Edwards equation |
| ecdsa_p256_sign, ecdsa_p256_verify | sc_p_sign, sc_p_verify | K owns deterministic signing, SEC1 decoding, point and scalar arithmetic |
| RsaVerifyScheme, rsa_verify_der | sc_rsa | K decodes DER and verifies SHA-256 PSS or PKCS1 v1.5 |

Run ./check.sh or ./check.sh bench after sourcing lane-env.sh. The baseline is AES-256-GCM sealing of the registry payload, alternating release runs with byte equality required.
