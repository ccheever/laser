# LLP 0038, Batching short sequences — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Batching.VdUY0a/panel/batching.txt, SHA-256 7d264e94f0baf338ba758900523ff3c61c3a13d2075bca2efc0c5cb9aaa522a4

**Disposition: Revise.** Keep the experimental port out of shipping Rust until per-workload parity is achieved (specifically `short`), scratch allocation is moved off the future/heap, and boundary test gaps are closed.

### Reachable Rust vs. K Differences
- **Direction markers & UAX #9 semantics:** `batch_weak`/`batch_finish` match `shipping-sequence.rs` across W1–W7, N1–N2, and I1–I2 (including updating `prev` before W7 so `L, EN, ET` resolves identically). Parity holds on valid non-bracket sequences.
- **Scheduling & handoff:** Aggregate poll counts and final credits match shipping, but `batch()` performs uncharged speculative reads, `sequence::pack`, and `bidi_bracket` lookups on trailing rejected candidates before truncating `cells`/`seq` (bounded by 23 cells scheduled, 64 sync). Scheduled batches also execute up to 253 charges non-preemptively, so equal credits do not guarantee equal time-to-yield.
- **Malformed state:** `sequence_batch` returns `0` on invalid classes or limit overflows, which `batch.rs.in` turns into a host `assert!` panic rather than a graceful fallback; `shipping-sequence.rs` does not panic on unexpected classes.
- **Allocation & cancellation:** Holding `cells: Vec<u64>` in `Groups::resolve` across `.await` keeps cancellation leak-free (loans end before suspension), but adds up to 2,048 B to `section` peak heap vs. `prior` and contributes to a 2,048 B scheduled future (nearly 2× shipping’s 1,056 B).

### Challenging the Comparisons
- **No per-workload parity:** `short` (5 scalars, 1 sequence) is confirmed **+32.8% slower** than `ship` in `section` (relink +28.9%) and trends slower in `public`/`prepare` because `self.ends.len() > 1` excludes it from batching, leaving it with 4 general K calls.
- **Layout vs. K vs. batching:** `K` vs. `aligned` and `abi` is **0 faster / 12 open / 0 slower** across all five stages; the −22% to −53% wins over `ship` are algorithmic/layout gains (packed `u64` words, scratch reuse, skipped `BTreeMap`/N0) that Rust gets identically.
- **Batching’s marginal share:** `K` vs. `single` is only 3/12 faster in `section` (−10% to −14%), 2/12 in `public`, and **0/12** in `scheduled`, `prepare`, and `full` (where `room / 11 ≤ 23` throttles scheduled batches). On `overrides`, ~80% of the −70.4% gain over `prior` comes from buffer reuse and the fused short-sequence pass, not multi-sequence batching. Removing 354 checks (`K` vs. `forced`) yields 0/12 confirmed wins.

### Making K Faster (Retaining Guarantees)
1. **Stack scratch & single-sequence eligibility:** Allocate a local `[u64; 256]` (or `[u64; 64]`) inside `batch()` rather than a `Vec` in `resolve`. This eliminates the heap allocation, peak-memory bump, and future bloat, and lets `self.ends.len() == 1` (`len ≤ 64`, fixing `short`) use the 1-call fast path.
2. **Class-mask pass skipping:** Accumulate a bitmask of seen classes in W1–W3 to skip W4 (no `ES/CS`), W5 (no `ET`), and neutral tracking when absent; host credit accounting remains unchanged.

### K Syntax, Proof Feedback & Friction
Surface syntax is clean and needs no additions, but verifier friction is material: nonlinear arithmetic failed on `6 * len` (forcing split host/K credit math), cutpoint inference failed on slice-length loops (forcing a dummy `0..<BATCH_CELLS` loop), ~10+ redundant in-loop bounds checks clutter `batch.lsrk.in`, and manual pass splitting was needed to drop verification from ~4s to ~0.55s.

### Consequential Omissions & Test Gaps
- **Untested `BATCH_LIMIT = 513` boundary:** 256 singleton `ET` sequences each incur both an ET-run and a neutral-run charge (`1 + 512 = 513`); `invalid.rs` only tests `257`.
- **Untested fallbacks:** No test covers `restart` outside `{L, R, AL}` or multi-run truncation when a bracket appears in a sequence’s second run.
- **Unaddressed future size:** The 2,048 B vs. 1,056 B future-size regression needs a mitigation plan before adoption.
