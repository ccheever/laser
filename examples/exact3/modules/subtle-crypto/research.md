# Port study

First differential slice covers GCM error order. See evidence.json for Lean, the three test builds, Wasm and the refused edit. The remaining interfaces are plans.

The 57 symmetric tests cover AES-GCM error precedence, both key sizes, 15/16/17-byte inputs, modified authentication data, HMAC on all three digests and multiblock derivations. K stages authentication before releasing plaintext. The K SHA-256 source comes from grants. SHA-384/512 uses data/crypto with an extra local segmented variant for HMAC. The 10,000 registry seals took median 1.638 ms Rust and 10.124 ms K. See oracle/baseline.json for seven pairs and process RSS. Table lookup timing leaks remain possible.
