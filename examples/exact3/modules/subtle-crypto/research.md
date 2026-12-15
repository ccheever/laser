# Port study

First differential slice covers GCM error order. See evidence.json for Lean, the three test builds, Wasm and the refused edit. The remaining interfaces are plans.

The 57 symmetric tests cover AES-GCM error precedence, both key sizes, 15/16/17-byte inputs, modified authentication data, HMAC on all three digests and multiblock derivations. K stages authentication before releasing plaintext. The K SHA-256 source comes from grants. SHA-384/512 uses data/crypto with an extra local segmented variant for HMAC. The 10,000 registry seals took median 1.638 ms Rust and 10.124 ms K. See oracle/baseline.json for seven pairs and process RSS. Table lookup timing leaks remain possible.

Ed25519 and P-256 brought the total to 73 replays. The seed mutation changed the mask from 248 to 240. The first seed gave “passed:1, failed:0” because bit 3 was already clear. A second seed with that bit set now refuses the same edit. The Montgomery context uses u32 limbs with u64 products. The original P-256 crate accepts left-padded 24–31 byte secrets, which the vectors exercise. Curve arithmetic branches on test secrets. This only demonstrates functional comparison.

[observed] The final replay adds DER parsing, positive 2048-bit PSS and PKCS1 v1.5 examples, wrong messages and out-of-range signatures, public error formatting and RNG refusal. The public fixtures in oracle/ are signatures of the three bytes msg under a disposable OpenSSL RSA key. Only the public key and signatures were retained. The Rust oracle checks both. See evidence.json for all 88 tests, 21 mutation selections and Lean residuals. Six unchanged unit tests and ten registry tests pass with src/lib.rs replaced in scratch.

[observed] The final AES baseline in oracle/baseline.json measured 1.615 ms Rust and 7.570 ms K per 10,000 operations, with median whole-process peak RSS 2,080,768 and 2,064,384 bytes. All arms allocate an output and compare results before sampling. These times include the native binding, exclude compilation and give no per-key timing guarantee.

[inferred] Profile only after independent security review. The implementation has variable-time secret-dependent table reads, branches and multiplication, no guaranteed erasure and no assurance against side channels. The RSA upper bound and comprehensive malformed SEC1, DER and low-order point sets lack differential coverage. The signing retry limit is 128 and slice lengths must fit u32. A working arithmetic port is not a shipping recommendation.

[observed] Vendor copies are unchanged from Exact3 K grants/sha256.lsrk, trust/{field,ed25519}.lsrk, data/crypto/sha512.lsrk and base text snapshot 001. The local segmented SHA-512 routine avoids allocating concatenated inputs. Update 1 imports only declarations of integer records. Here the joined private helpers share fixed arrays and the standalone Wasm entry, so the update removed no join.
