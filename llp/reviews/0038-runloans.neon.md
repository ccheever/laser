# LLP 0038, Dense run widths — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same dense run draft, code, proof model and first timings. See LLP 0038 for revisions, additional tests and final results.
**Input:** Laser-RunLoans.vM67tq/panel/runloans.txt, SHA-256 4317ba990636cdd6cfede3a7d76d97ced3132ae52402d68e714882a901ccedc6

**Verdict: Keep experimentally; retain shipping Rust.** The draft recommendation is sound, but adoption is blocked: primary workloads (`captures`, `spaced`) never trigger the dense path, K still trails optimized Rust (`plain`/`matched`) on primary segments, and the dense path itself loses 10–14% to local Rust (`host`).

**Findings & Challenges**
- **Correctness:** Index arithmetic and overflow guards in `dense_offsets`/`intrinsic_dense` are solid. Minor state hygiene issue: `Cursor::step` calls `rewind()` before `intrinsic_dense`, yet `Cursor::measure` immediately writes `self.next = step.next`, leaving a stale `next` with `ordered: None`.
- **Ownership across callbacks:** Safe today because `Dense<'a>` borrows `&'a CachedRun` from immutable `Prepared` (`Rc<PreparedCore>`), K retains no pointers, and reentrant paints use fresh stack cursors. However, `ptr::eq` identity silently breaks if `CachedRun` ever gains interior mutability or address reuse.
- **Verification:** Lean proves rank arithmetic (`offsetRank`), amortization (`charged`), and 976 safety sites, but leaves unverified `dense_offsets`, `intrinsic_sum` (float/spacing/`fit`), `Dense` transitions, and host lifetime invariants.
- **Syntax & Ergonomics:** K code is readable, but the FFI boundary is brittle: 10–13 positional arguments repeated across `intrinsic_run`/`walk`/`dense`, manual `SafeBits` unpacking, and a meaningless `WidthStep.next` return on dense calls.
- **The Delay (`ceil(n/64)`):** Too conservative. K forfeits 16–42% vs `eager` on `segments_ascii`, `width_large`, `many32`, and `many64` (where 98 segments miss the 97-request warmup entirely), while saving only ~1.7 µs on `width_few`.
- **Rust Comparisons:** `ship`/`plain`/`matched` confound results with differing surrounding code and 1.6–23× more allocations. Only `host` isolates K's boundary cost—revealing a 10–14% penalty on dense workloads.

**Beating Optimized Rust (with guarantees)**
1. Eliminate per-segment FFI overhead via batched segment evaluation in K or cross-language LTO/inlining of generated wrappers (preserving IR-level `certify` checks).
2. Replace `ceil(n/64)` with a small constant or break-count-aware threshold to recover `eager`'s 16–42% gains.
3. Optimize the short-walk/general paths that actually execute in primary workloads.

**Language RFC:** **No.** Argument bloat is solvable with existing K records; wrapper inlining/LTO is a toolchain optimization, not a language feature.

**Blockers (to adoption)**
- Fails parity gate on primary `segments_*` (`+6.9–9.9%` vs `matched`/`plain`) and remains open on integrated primaries.
- 10–14% boundary overhead vs `host`.
- Uncontrolled allocation/code differences in `matched`/`plain` baselines.

**Follow-ups**
- Tune delay heuristic; benchmark batched K calls or LTO wrapper inlining.
- Bundle FFI parameters into a record; remove dead `next` assignment.
- Extend verification to `dense_offsets` and `Dense` state transitions.
