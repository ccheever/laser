# Trust study

Origin validation passed 9,620 native comparisons against valid_origin_url, including seeded candidates, ports, percent escapes, DNS and compressed or mixed IPv6. The K test passed on three arms and Wasm32. The accepted alphabet is ASCII, so checking membership rejects malformed UTF-8 as well. K uses only local counters here. The pinned explorer has no direct origin test.

The revised instructions superseded the initial seven-pair timing plan before the integrated verifier was measured. The single paired measurement appears below.

The verifier uses the other assigned crate's SHA-512 prefix path, joined before field.lsrk and ed25519.lsrk. K owns scalar reduction, point decoding, field arithmetic and the double scalar multiplication. The RFC 8032 vector and its bit flip passed on all arms. The first native comparison matched ring on 192 signatures and 72 hash calls. Inputs include altered messages, R, S and keys, plus low-order and noncanonical candidates. This is public-input variable-time code and has had no independent cryptographic review. The sample cannot establish equivalence over all encodings. Keep ring in production.

Parsing uses a fixed descriptor, a decoded byte bank and borrowed source spans. No signature copy shadows another. An ordinary error leaves the public parse buffers unchanged. Serializer refusal can leave an unpublished prefix. It must be discarded. In 1,620 native cases the Rust comparison matched payloads, counts, re-encoded signatures, serialized role metadata, malformed details and short-buffer retries. Checks included truncation, byte substitutions, u64 overflow, noncanonical decimal input and raw UTF-8. The representation covers the bounded protocol domain. The initial fixed-size writer covered canonical IDs only. The later variable-length writer described below also handles malformed labels.

After the lane rule change, oracle/record.sh intercepts the public calls in a scratch copy of explorer.rs. It runs the original assertions against the unmodified library, preserving each state input, expected error, counter, published root and ordered verifier transcript. oracle/vectors.gz is a compressed text capture, compared after decompression. Checking uses one paired benchmark only. The verifier trait also needs an explicit K request and answer path for delivery's observed verifier.

The full verifier matched 61 state calls, both directly and through explicit trait completions. The native harness checked 215 ordered requests. Three-arm replay matched the policy vectors with these exact key, signature and message tuples and separately checked all 111 distinct tuples with K Ed25519. Repetition is deduplicated only in the primitive test list. A second check with the actual K verifier in the combined call uses native generated bindings. The initial 243-test pass took about 73 seconds. Splitting chain iteration and publication into helpers resolved `function 84 failed Lean cutpoint check, function 85 failed Lean cutpoint check`. A native cache hit after exporting the hex helpers caused undefined symbols for laser_trust_decode and laser_trust_encode. The build now isolates cache keys by source digest. The new record import pin does not remove the fixed-array and std joins.

## Revised replay

Intercepting the explorer's fixture helpers added serialized documents, key IDs and message hashes to the state calls. The resulting 553 operations include 74 documents, 100 hashes, 272 key IDs, two independent Ed25519 inputs, two explicit parse failures, 42 origins and 61 verification calls. The gate compares the full Rust capture before generating tests. The 111 distinct verifier tuples come from the 215 ordered requests embedded in the verification calls. An initial K helper used named arguments in the wrong order and received LSR0109. Reordering msg and sig fixed it. The 372-test run passed in all three arms, including two standard library tests. Wasm passed the 370 crate tests. Lean approved 897/1265 native sites with 368 residual checks and 1287/1661 Wasm sites with 374 residual checks. The larger Wasm artifact includes the embedded replay vectors. These are check counts, not cryptographic proofs.

The Rust-facing serializer now also accepts variable-length UTF-8 key labels and lists above parser limits through the counted row representation. This preserves construction of invalid fixtures without granting them authority. The verifier assumes a valid persisted state, including canonical IDs and a bounded epoch, and a VerifiedRoot whose metadata agrees with its authenticated root bytes. The verified root is parsed again at the release boundary. The adapter replays the ordered callback transcript when the caller supplies a verifier. This makes the high-signature custom path more expensive and is separate from the direct K path. No callback is invoked twice for the same request. The gate checks that property by comparing each tuple in order.

The first adapter link reported `Undefined symbols for architecture arm64: "_laser_trust_decode", "_laser_trust_encode"`. The cache workaround and reproducer are in lane BLOCKERS.md. SDK and archive tool setup are shared with data/crypto. Update 1 supports native flat record declarations. No repeated record declaration is present here. Standard library functions, fixed arrays and explicit targets still require the standalone build.

## Integration and one smoke measurement

All 32 targeted K mutations failed their selected tests. The unchanged explorer passed six tests against the adapter and exact-delivery passed 109, with one upstream ignore. The filtered child run inside delivery is not counted twice. There was no independent reviewer in this lane.

The named workload repeats the same signed-head update 128 times with a single target signer, no rotation, sequence 42 and time floor advancing from 1 to 51. Both implementations verified the signatures, returned success and accumulated the same checksum from sequence, time, check count and the first targets digest byte. The driver is optimized with Rust thin LTO and K release. The single check.sh bench row was

```
Rust ns   Rust RSS bytes   K ns       K RSS bytes   checksum
4052042   2506752          98957125   2342912       38272
```

K took about 24 times as long here. The K call reuses a packed request and preallocated outputs. Rust materializes its owned outcome on each iteration. RSS covers the whole process including both implementations. This sample neither isolates allocation costs nor establishes production parity. Leave shipping Rust in place.

## Post-audit and compiler 2f0700f0

After the two audit rounds and Update 3 (`2f0700f0`), the crate closed all audit findings: K matches Rust on all seven hand-built state probes (`VerifiedRoot.root` edits, empty `root_bytes`, arbitrary epoch ID lists/labels, and `total_sig_checks` overflow), guards all five security-relevant mutants plus bit-255 of `S` and all 253 scalar bits, adds parted 4 GiB support (`trust_sha256_part/last`, `trust_ed25519_part/last`, `trust_path_part`, and oversize clamping in `parse`), and runs unedited via POSIX `sh` from a clean copy with only `$KPORT/env.sh`.

On compiler `2f0700f0` and Rust `1.100.1`: 1,353 replayed vector operations (124 distinct verifier calls), 920/920 three-arm tests, 918 Wasm tests, LEAN 1063/1489 native64 and 1997/2429 wasm32, 1,001,620 origin comparisons, 4,645 `ring` edge comparisons, 1,000,000 generated Ed25519 comparisons (61,538 accepted, 938,462 rejected, 0 mismatches), 1,620 parser comparisons, 205 direct/trait comparisons (516 ordered verifier requests), parted `2^32+77` byte SHA-256 and Ed25519 matching Rust, 52/52 mutations refused in `oracle/mutate.sh`, 6 `exact-trust` + 109 `exact-delivery` tests (1 upstream ignore), 143 public state comparisons (2 panics with equal messages), `2^32+77` byte public checks (`valid_origin_url`, `sha256_bytes`/`sha256_hex`, `RingEd25519Verifier::verify`, `parse_root`), and 1,000,000 generated metadata sets. Seeding skip-K faults into `RingEd25519Verifier::verify`, `valid_origin_url`, and `sha256_bytes` in the adapter caused `oracle/integrate.sh` to fail on all three (R9).

The single `check.sh bench` smoke row on `2f0700f0` was `4682541 2605056 117572625 2605056 38272` (Rust 4.68 ms, K 117.57 ms, peak RSS 2,605,056 B each, checksum 38272).
