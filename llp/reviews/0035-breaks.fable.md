# LLP 0035 break-token ownership — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Breaks.sdJLX4/panel/breaks.txt, SHA-256 `1a8c8ce07ba07c27e85ae1e90fb23cedbe0dab935886541656cf92c22e3af12e`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Direction: keep Rust; treat this as a language probe (the API is test-only). Run one bounded second pass as a factorial, not hash-only.** Confidence: ~90% on keeping Rust, ~75% that word hashing alone still loses to the original. Figures are arithmetic on the packet, not measurements.

**1. The bar is the original, and the loss is structural.** K is 4.0× slower direct and 1.87× integrated at 257 bytes. The matched control transliterates K's design and is itself ~4.2× slower than the original, so it tests codegen parity, not optimized Rust. Each job hashes 65,792 bytes through a serial xor-multiply chain; assuming ~4 cycles per byte that is ~55–60 µs of K's 107. A word hash, already expressible in K, should leave about 2× direct and 1.3× integrated. The remainder is copy-in where Rust adopts the Vec, 16 stored bytes per 8 of payload, and byte-wise copy-out.
*Test:* one run crossing hash {byte, word} × storage {8-byte links, 64-byte blocks, contiguous} × language against the original, stop rule fixed first. With power-of-two `hash%size`, fold high bits and check chain lengths on near-identical inputs.

**2. The timing cannot resolve K against matched.** Each process times only 3–11 ms, against 0035.002's long-sample rule. Identical-binary intervals reach −8.5% and +10.6%. On integrated/8, K's median is 5% below matched while the paired change is +3.1%. Don't count −4.08% [−8.83, −0.26] as a win; matched's variable-length `chunks(8)` copies may handicap it.
*Test:* ≥1 s in-process samples, a `chunks_exact` control, hash-only and precomputed-hash arms, a reserved confirmation run.

**3. The boundary costs a real loss at 8 bytes.** K's extra 1.09 µs against matched over 1,024 crossings is about 1.1 ns each. Read takes two calls and two ID lookups, and `length` demands mutable access, forcing `RefCell`. `NONE` merges five refusals that the adapter turns into panics, so retry is never exercised through Rust.
*Test:* return the length from `copy_bytes` for a one-call read; give matched the two-lookup read as a control.

**4. Arena loop bounds: right workaround, incomplete diagnosis.** The missing fact is that `link` only stores elements, so it preserves extent. The snapshot proves the loop extent but leaves `tokens.at(i)` checked. The `while` variants that also passed re-read the length, changing behavior under a growing callee; never suggest them.
*Test:* infer an extent-preserving summary per `edit` arena, with controls that shrink, grow, replace, and pass one arena twice. This buys proofs, not speed: matched Rust carries the same checks.

**Language and compiler: change narrowly.** Add range-checked bulk byte `copy`/`equal` lowering to memcpy/memcmp; in-place element field stores (`buckets[a].by_id=slot`), removing the stale-copy hazard in `link`; and shared-access binding for owner methods proven non-mutating. Owner invariants over stored links are the one lever safe Rust lacks, but classify the 54 retained checks and profile first. Keep the three deferred RFCs deferred.
