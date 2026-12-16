# Port study

[observed] The first four comparisons isolated GCM error order. See evidence.json for Lean, the three test builds, Wasm and refused edits.

[observed] The 57 symmetric tests cover AES-GCM error precedence, both key sizes, 15/16/17-byte inputs, modified authentication data, HMAC on all three digests and multiblock derivations. K stages authentication before releasing plaintext. The K SHA-256 source comes from grants. SHA-384/512 uses data/crypto with an extra local segmented variant for HMAC. The 10,000 registry seals took median 1.638 ms Rust and 10.124 ms K. The final repeat below supersedes these first samples. Table lookup timing leaks remain possible.

[observed] Ed25519 and P-256 brought the total to 73 replays. The seed mutation changed the mask from 248 to 240. The first seed gave “passed:1, failed:0” because bit 3 was already clear. A second seed with that bit set now refuses the same edit. The Montgomery context uses u32 limbs with u64 products. The original P-256 crate accepts left-padded 24–31 byte secrets, which the vectors exercise. Curve arithmetic branches on test secrets. This only demonstrates functional comparison.

[observed] The final replay adds DER parsing, positive 2048-bit PSS and PKCS1 v1.5 examples, wrong messages and out-of-range signatures, public error formatting and RNG refusal. The public fixtures in oracle/ are signatures of the three bytes msg under a disposable OpenSSL RSA key. Only the public key and signatures were retained. The Rust oracle checks both. See evidence.json for all 88 tests, 21 mutation selections and Lean residuals. Six unchanged unit tests and ten registry tests pass with src/lib.rs replaced in scratch.

[observed] The final AES baseline in oracle/baseline.json measured 1.615 ms Rust and 7.570 ms K per 10,000 operations, with median whole-process peak RSS 2,080,768 and 2,064,384 bytes. All arms allocate an output and compare results before sampling. These times include the native binding, exclude compilation and give no per-key timing guarantee.

[inferred] Profile only after independent security review. The implementation has variable-time secret-dependent table reads, branches and multiplication, no guaranteed erasure and no assurance against side channels. The RSA upper bound and comprehensive malformed SEC1, DER and low-order point sets lack differential coverage. The signing retry limit is 128 and slice lengths must fit u32. A working arithmetic port is not a shipping recommendation.

[observed] Vendor copies are unchanged from Exact3 K grants/sha256.lsrk, trust/{field,ed25519}.lsrk, data/crypto/sha512.lsrk and base text snapshot 001. The local segmented SHA-512 routine avoids allocating concatenated inputs. Update 1 imports only declarations of integer records. Here the joined private helpers share fixed arrays and the standalone Wasm entry, so the update removed no join.

## Clean checkout audit

[observed] The first kmutate sample tried 347 edits in the nine implementation files and 50 in the vendor copies. Ninety-nine survived. Exact-width HMAC keys, the Ed25519 compressed sign bit, low-order field reductions, exceptional P-256 point additions, out-of-range scalars and RSA encoded messages needed more coverage. The new RSA vectors include trailing exponent bytes, a signature increased by the modulus and a unit exponent with a matching encoded message. Rust refuses all three. The internal padding tests exercise rejection paths that an earlier signature mismatch can hide. The 21 selected mutations in check.sh remain separate.

[observed] The signing loop and verifier share the scalar range predicate. The new tests check rejection before publication, the retry bound, the loaded coordinate width and both halves of the signature. The final P-256 sweep rejected all 40 sampled faults. mutation-survivors.tsv records equivalent edits across the sweeps. The tests provide no assurance of constant-time behavior or resistance to fault injection.

[observed] A combined key creation, signing and verification replay exhausted Pilot fuel in test_sc_seed_limits and test_sc_seed_pair. Both native arms returned true. The Rust oracle now harvests each stage on the same inputs, so each comparison has its own Pilot budget. The native runtime tests also exercise the combined path. K owns the opaque key loan, public span, compact and alternate Debug strings and signing calls. The host supplies system entropy and ties the borrowed result to its Rust owner.

[observed] With RUST_TREE unset the archived K build passed 105 committed Rust comparisons and 26 supplemental tests on optimized native, ASan/UBSan, Pilot and Wasm. The digest in evidence.json covers the combined suite. The initial compiler and benchmark figures above are historical.

[observed] The archive run also passed six unchanged crate tests, ten registry tests and three additional runtime exercises. The latest seven pairs for 10,000 AES-256-GCM operations gave median Rust and K times of 2.189 and 11.364 ms, and peak RSS medians of 2,080,768 and 2,064,384 bytes. The hosts were shared and the benchmark includes native loan and allocation overhead. Keep the production implementation.

## Independent audit response

[observed] The original decoder refused the reported compact point. SEC1 tag 05 uses the smaller field representative, which can have either parity. The K suite now includes the exact observed signature and a private point with x zero whose smaller y is even. The native transcript from four signing keys compares 139,264 results, including every tag, lengths 0 through 67, and tampered messages. Inserting a redundant high zero in S isolates the signature length guard. A trailing extra byte also changes the numerical signature and could mask removal of that guard.

[observed] The new HMAC cases cover the 112-byte padding threshold on both wide hashes. The AES comparison uses 4096 bytes. Selecting each test's reachable declarations before editing prevents the identically spelled padding formula in the vendored digest from taking the HMAC fault. The high-counter mutation must parenthesize the shift after truncation to compile. Only an executed test failure counts as a fixed refusal.

[observed] K now authenticates GCM windows with a running GHASH and byte count and computes PBKDF2 at aligned offsets. The host holds output until completion. Tests compare split calls and probe the 4 GiB carry and final legal counters. The AES probes use OpenSSL ECB on explicit counter blocks. The PBKDF2 probes use the Rust HMAC of salt followed by the big-endian block number for one iteration. This verifies offset behavior without allocating an entire large output.

[observed] The final clean archive on compiler update 3 passed 125 reference and 29 supplemental cases on both native builds, Pilot and Wasm. It refused 33 fixed edits, passed six original unit tests and ten registry tests, plus four supplemental runtime tests. The 10,000-seal release benchmark medians were 1.882 ms in Rust and 12.373 ms in K with peak process RSS medians of 2,064,384 and 2,048,000 bytes. This shared-machine result gives no assurance about timing leakage.

## Rounds 2 and 3

[observed] The HMAC implementation and the Ed25519 implementation have separate SHA-512 finalization paths. A message at the HMAC boundary did not test the vendor hash. A 32-byte prefix and 80-byte message now reach that line in the vendor code. For PSS, an arbitrary damaged signature usually fails several checks. A masked padding bit flip in an otherwise valid block isolates the zero-padding test.

[observed] The generated comparisons use a fixed seed to vary payloads, key and signature lengths, algorithm selections, tag bytes and DER fields. The reported counts include malformed input refusals. A valid signature verification costs much more than rejecting an invalid length. The SEC1 transcript and valid-answer vectors remain separate checks. Of 397 seeded edits, ten initially survived. Four had equivalent control flow and the other six are now refused by tests for the vendored Unicode routines.

[observed] On compiler 91ed8193 the clean archive passed 130 reference and 30 supplemental cases on each native arm, Pilot and Wasm. Lean approved 794 sites and retained checks at 419 per target. The full run refused 35 fixed edits, matched 10,000,000 generated comparisons and rejected all 16 Rust bypasses. The adapter passed 6 crate, 10 registry and 4 supplemental tests.

[observed] Seven release pairs for 10,000 AES-GCM seals gave median Rust and K times of 2.151 and 11.891 ms. Median peak RSS was 2,080,768 and 2,064,384 bytes respectively. These measurements replace the earlier baseline on a shared macOS arm64 host.

## Round 4 on compiler 3214567e (Update 7)

[observed] The seeded hmac_verify control executes sc_verify and then returns the original Rust answer. Comparing the public verification result after changing the K status exposes that fault. The cryptographic implementation and its vectors were unchanged. The comparison includes malformed input refusals. SEC1 adds 139,264 separate outcomes. No timing resistance or guaranteed key erasure was established.

[observed] The clean archive of 15ac1eee87 passed 130 reference and 30 supplemental cases on each native arm, Pilot and Wasm. Lean approved 797 sites with 416 residual checks per target. The full run rejected 35 fixed edits and matched 10,000,000 generated inputs. The adapter passed 6 original, 10 registry and 4 supplemental tests. All 16 probes detected a missing K call on Rust and observed a changed answer or effect on the instrumented adapter. The ignored-result control failed as required in calls::verify.

[observed] The per-file sweep totals were 397 seeded, 387 refused immediately, 6 after added tests and 4 equivalent. Each file retains the compiler recorded in mutation-sweep.tsv. Base snapshot 007 matched. The driver in 4a4282029b adds a completion and path check on the single joined file in every laser test call. The K-only run and the fixed fault loop were checked again with this validation.

[observed] Seven alternating release pairs for 10,000 AES-GCM seals gave median Rust and K times of 4.158 and 29.938 ms. Median peak RSS was 2,080,768 and 2,048,000 bytes respectively. The host was shared.

## Updated ownership checks

[observed] The Update 7 baseline was repeated from a clean archive with the stricter test report checks. Implementation, vectors and tests were unchanged. The previous per-file mutation records remain applicable. These are comparison routines without timing resistance or guaranteed erasure.

[observed] Archive ee5437ad47 on 3214567e passed 130 reference and 30 supplemental K cases per arm. Lean approved 797 sites and kept checks at 416 per target. The full check rejected 35 fixed changes, matched 10,000,000 generated cases and passed 6 original, 10 registry and 4 supplemental tests. All 16 operation probes rejected the original Rust bypass and detected an altered K result. The ignored-result control failed as required.

[observed] Seven alternating release pairs for 10,000 AES-GCM seals had median times of Rust 1.899 ms and K 12.203 ms. Median peak RSS was 2,080,768 and 2,048,000 bytes. The host was shared.

## Round 4 replay

[observed] Export 3075ac82d4 on 3214567e passed 130 Rust-derived and 30 supplemental K tests on each native arm and Wasm. Lean approved 797 sites and retained 416 checks per target. All 35 fixed edits produced named test failures. The release differential compared 10,000,000 generated cases and observed 38,920 changed public answers on sampled repeats. Its partial Rust fallback failed with `missing K call sc_p_verify in p_verify`. The ordinary overlay passed 6 crate, 10 registry and 4 supplemental tests. All 16 fixed probes detected bypasses and changed answers. The separate discard control failed as required.

[observed] The generated bindings differed only in the command comment across two scratch directories on this Mac. Replacing the source path made the watched digests equal. The Linux reviewer ran the preceding revision’s native stages. This comparison did not test the revised probes on Linux.

[observed] For 10,000 AES-GCM seals, the seven-pair release medians were Rust 1.838 ms and K 10.893 ms. Median peak RSS was 2,080,768 and 2,064,384 bytes respectively on the shared host.

[observed] In an additional scratch trial the selective fallback called K first with the generated arguments, discarded that result and returned the original Rust answer. The comparison failed with `ignored K result sc_p_verify in p_verify at 0`. This trial is separate from the automatic selective bypass and fixed discard controls.
