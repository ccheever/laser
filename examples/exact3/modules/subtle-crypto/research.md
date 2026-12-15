# Port study

First differential slice covers GCM error order. See evidence.json for Lean, the three test builds, Wasm and the refused edit. The remaining interfaces are plans.

The 57 symmetric tests cover AES-GCM error precedence, both key sizes, 15/16/17-byte inputs, modified authentication data, HMAC on all three digests and multiblock derivations. K stages authentication before releasing plaintext. The K SHA-256 source comes from grants. SHA-384/512 uses data/crypto with an extra local segmented variant for HMAC. The 10,000 registry seals took median 1.638 ms Rust and 10.124 ms K. See oracle/baseline.json for seven pairs and process RSS. Table lookup timing leaks remain possible.

Ed25519 and P-256 brought the total to 73 replays. The seed mutation changed the mask from 248 to 240. The first seed gave “passed:1, failed:0” because bit 3 was already clear. A second seed with that bit set now refuses the same edit. The Montgomery context uses u32 limbs with u64 products. The original P-256 crate accepts left-padded 24–31 byte secrets, which the vectors exercise. Curve arithmetic branches on test secrets. This only demonstrates functional comparison.
