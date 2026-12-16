# LLP 0035 fragment observation — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory review of the whole graph link results and a private completion experiment in LLP 0035 and 0035.002. The completion trial follows the review.
**Input:** Laser-Calls.OaERLs/panel/hint.txt, SHA-256 7ffefdac023a8f3f0c1ed0761e2695fa69479f6ceb1c82519497a8b5cc86c02f

**Scope:** Private optimization experiment (non-shipping Exact3 adapter; no K compiler changes).

**1. Hint safety — harden host dispatch before testing**
[observed] `complete` and `retire_prefix` re-validate `origin` and `id` against `cells.at(queue.head)`. `drain` routes `tag==8` with `limit>=2` to `try_retire`, drops removed `Fragment` values inside `release_one`, and drops the storage borrow for `Release::Items`.
[inferred] K’s graph invariants remain safe if `queue.count>0` is checked before peeking and the 36-bit work word sits above the 3-bit status. The real hazard is host-loop divergence: bypassing `take()` can skip `try_retire` on hinted `tag==8`, miscount `limit`, or leak a hint across `Release::Items` or `Fragment` drop/unwind. Hold the hint in a single-iteration `Option<u64>`, clear it on every branch, and route it through `take()`’s exact dispatch.

**2. Whether to try it — defer or strictly time-box**
[observed] Intervening advances are 7–11% of traced calls (6,655/51,290/7,120). Whole-graph ThinLTO already yielded ~0% on the three layouts (+0.13% vs opaque K), yet K still trails matched Rust by +2.45% and original Rust by +5.73%.
[inferred] Cutting 7–11% of cheap read-only peeks is low-leverage and risks `u32`-to-`u64` out-pointer ABI regression. Defer unless the ignore-hint control shows zero cost and you want a quick ceiling check.

**3. Rust comparison fairness — align baselines and explain divergence**
[observed] K trails matched Rust by +12.50% on burst-with-cleanup but beats pinned original Rust by −18.19%. Linker builds mix Clang 22 (Armv8-A/macOS 11) with Rust 1.100.1/LLVM 23, and test counts differ (279/273/262).
[inferred] Comparing hinted K only to unmodified Rust conflates algorithm and language. Keep the four-way matrix (old/new K × unmodified/hinted matched Rust), match target/LTO flags, and explain the matched-vs-original Rust gap before gating parity.

**4. Faster K without weakening guarantees — target dominant costs**
[observed] Count transitions (32–37% of calls) and queue-length checks (14–25%) dwarf intervening advances; the owner retains 156 runtime checks (280/436 approved), and dense 1,024-pair lags matched Rust by +123.13%.
[inferred] Prove away the 156 owner checks, profile `fragment_counts` codegen on the dense kernel, and audit `try_retire`’s `n<6` directory-scan overhead.
