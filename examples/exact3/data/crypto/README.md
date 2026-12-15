# exact-data-crypto in Laser K

The original crate is the reference. Rust supplies the oracle and an integration adapter. All lengths and indices are u32. Output storage belongs to the caller. K allocates temporary blocks and decides when to publish. No borrowed view survives a call. A trap discards unpublished work.

| Rust public item | K interface | Owner |
| --- | --- | --- |
| AgentStream (Clone, Debug) | 33-word crypto stream buffer, copy by value | Caller keeps the opaque snapshot. K alone constructs and advances it. |
| AgentStream::new(seed, label) | crypto_new | K validates UTF-8 and pads the seed and nonce. |
| AgentStream::fill | crypto_fill | K owns counter, cached block and cursor. Caller owns destination. |
| Sha (Sha256, Sha384, Sha512) | CRYPTO_SHA256, CRYPTO_SHA384, CRYPTO_SHA512 | K algorithm tags in bits |
| digest | crypto_digest | K selects SHA-2 and writes 32, 48 or 64 bytes. |
| MAX_RANDOM_BYTES | CRYPTO_MAX_RANDOM_BYTES | K constant for consumers. The stream itself has no draw cap. |
| format_uuid | crypto_format_uuid | K writes 36 UTF-8 bytes or returns zero on bad size. |

## Reproduce in Bash

From this folder on the lane Mac, run

```bash
source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
bash check.sh
bash check.sh bench
```

The offline cargo cache must contain Exact3's locked dependencies, including ibex3 d0d501f0. This lane uses its scratch/cargo-home after one locked Cargo fetch. The reference workspace checks all retained version and checksum pins. The adapter runs in a scratch copy of the full workspace. It replaces the crate body and appends its original inline tests unchanged. The join script combines K lowered by Laser with std/sha256.lsr and std/utf8.lsr. Native, sanitizer and Pilot replay 108 operations in 32 ordered groups, one private-state test and two standard library tests. Wasm executes the 33 crate tests.

The oracle holds 361 lines of harness code and 108 lines of recorded data. Its 52-line adapter and generated ABI are outside the port count. The harvester uses a verbatim private stream implementation from the pinned source for the inaccessible keyed constructor fixture. Public calls link the unmodified crate. The generated vectors must match oracle/vectors.txt before replay. The dependent test suite has one upstream ignore for the SDK bundle matrix.

Supply 33 u32 words for the stream. Initialize with crypto_new before drawing. Copy all words together to clone and discard them together to release. The format is private. False means malformed label, wrong state size or invalid stream header/cursor. Invalid digest tag or insufficient capacity returns zero. Destinations are unchanged on these refusals. These deterministic bytes reproduce the agent stream.
