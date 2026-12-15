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

K implements all listed arithmetic. Never use these variable-time routines with production secrets. The Mach host adapter gets 32 random bytes from /dev/urandom, transports fixed-size keys and errors, and lends result storage. No ring or p256 call is made by the adapter. The original test still uses p256 to supply its independent public key. Failed authentication leaves the output unchanged. Other statuses authorize publication only on zero. A short loan (99) can be retried with larger storage. Drop local work on a trap. K uses fixed local scratch and never keeps a view after return.

The oracle is 340 Rust lines plus 9 benchmark lines and the adapter is 246 Rust lines. Python orchestrates the build and Node runs the Wasm checks. Generated bindings stay in scratch. Run from this directory with the lane environment. The original crate remains the production implementation.
