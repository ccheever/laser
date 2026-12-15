# exact-data-crypto in Laser K

The original crate is the reference. Rust supplies the oracle and an integration adapter. All lengths and indices are u32. Output storage belongs to the caller. K allocates temporary blocks and decides when to publish. No borrowed view survives a call. A trap discards unpublished work.

| Rust public item | K interface | Owner |
| --- | --- | --- |
| AgentStream (Clone, Debug) | 33-word crypto stream buffer, copy by value | Caller keeps the opaque snapshot. K alone constructs and advances it. |
| AgentStream::new(seed, label) | crypto_new | K validates UTF-8 and pads the seed and nonce. |
| AgentStream::fill | crypto_fill | K owns counter, cached block and cursor. Caller owns destination. |
| Sha (Sha256, Sha384, Sha512) | CRYPTO_SHA256, CRYPTO_SHA384, CRYPTO_SHA512 | K algorithm tags in bits |
| digest | crypto_digest, crypto_sha256_part/last, crypto_sha512_part/last | K selects SHA-2 and writes 32, 48 or 64 bytes; parted calls handle inputs >= 4 GiB. |
| MAX_RANDOM_BYTES | CRYPTO_MAX_RANDOM_BYTES | K constant for consumers. The stream itself has no draw cap. |
| format_uuid | crypto_format_uuid | K writes 36 UTF-8 bytes or returns zero on bad size. |

## Reproduce in POSIX sh

With `LASER`, `LASER_LEAN_CHECK`, and `EXACT3_BASE` (or `RUST_TREE`) set in the environment (e.g. `. ~/k-port/env.sh`), run from this directory:

```sh
sh check.sh
sh check.sh bench
```

The offline cargo cache must contain Exact3's locked dependencies, including ibex3 d0d501f0. The reference workspace checks all retained version and checksum pins. The adapter runs in a fresh scratch copy of the full workspace, replaces the crate body, and appends its original inline tests unchanged. The join script combines K lowered by Laser with `std/sha256.lsr` and `std/utf8.lsr`. Native, sanitizer, and Pilot replay 117 operations plus private edge tests and two standard library tests (50 three-arm tests, 48 Wasm tests). Six of the operations take Rust's SHA-256 and SHA-512 state after a prefix of 2^29 bytes or more and check the last part, so the high word of the bit length is tested without hashing 512 MiB in K. The differential driver compares 3,011,009 generated and boundary inputs against Rust (digests lengths 0..=520 and block boundaries, parted hashing, stream UTF-8 cuts and counters past 256/65,536/`u32::MAX`, and UUIDs). `oracle/mutate.sh` refuses 36 seeded faults. `oracle/public.rs` compares 130,118 public rows including `AgentStream`'s `Debug` format and `2^32+77` byte fills and digests. `oracle/skipk.sh` (rule R9) changes what each of the 8 K exports the adapter calls answers, relinks the adapter, and requires the public rows (or the crate's own tests) to disagree with Rust's. An adapter that answered in Rust or skipped K fails the check.

`kmutate` was run once on each K file, with every fault and the K replay as its test. The outputs are in `oracle/kmutate/`. Every survivor either has a test now or a line in `mutation-survivors.tsv` saying why the changed program is the same program. `kmutate` is not part of `check.sh`, because a full sweep takes hours of a shared machine.

The harvester uses a verbatim private stream implementation from the pinned source for the inaccessible keyed constructor fixture. Public calls link the unmodified crate. The generated vectors must match `oracle/vectors.txt` before replay. The dependent test suite (`exact-js-ibex`, 165 passed) has one upstream ignore for the SDK bundle matrix.

Supply 33 u32 words for the stream. Initialize with crypto_new before drawing. Copy all words together to clone and discard them together to release. The format is private. False means malformed label, wrong state size or invalid stream header/cursor. Invalid digest tag or insufficient capacity returns zero. Destinations are unchanged on these refusals. These deterministic bytes reproduce the agent stream.
