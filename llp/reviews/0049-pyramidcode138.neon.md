# LLP 0049.015, Frozen pyramid — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/pyramidcode138.txt, SHA-256 b13edbcb316f8a7629a990d727a3f43922b2ee13115ff45035bf04672103f3bd

**Correctness & Benchmarking Errors**
1. **Layout lock-in (`driver.c:timed`):** `assert(!memcmp(reference, table.ptr, 4*len))` contradicts `brief.md` ("Layout is yours"), blocking non-row-major layouts.
2. **Untested ABI edge case (`driver.c:invalid`):** `invalid()` never passes `ptr=NULL, len=0` despite `brief.md` requiring ABI-valid zero-length slices.
3. **Flawed bootstrap (`measure.py:interval`):** `rng.choices(samples, k=4)` resamples four fixed mod-64 alignment strata as random clusters (35 multisets), distorting CIs; resample trials within fixed strata instead.
4. **Confounded / hot-cache timing (`driver.c`, `diagnose.py`):** `timed()` warms `input`/`output` via `make`+`memcmp` before looping on identical buffers, uses `reps=3` at 1920×1088, and `diagnose.py` pairs `sliced_make` with `natural_read` while other arms use `tuned_read`.

**Equivalence with Rust**
- Primary K (`pyramid.lsrk`) is scalar SWAR with per-row slicing, not equivalent to `tuned_make`'s unchecked raw-pointer NEON.
- Diagnostic `four`/`eight` replace K's outer loop and `read` with unchecked C (`traverse.c`) and Rust (`tuned_read`), and rely on 84 replay cases rather than a machine-code proof.
- `sliced_make` shows checks do not cause the large-frame gap: safe slice/chunk checks match `tuned_make` at 640×384 and 1920×1088 (`0.98–1.00×`), costing overhead only at 48×32 (`1.37×`).

**Making K Faster with Checks**
1. **Fix the SIMD kernel:** `four`/`eight` lose 13–16% to `paired` on identical C traversal because `ld2` + 6× `uaddl`/`uaddw` cost more uops than `paired`'s plain `ldp` + hoisted-mask `tbl`/`uaddlp`/`uadalp`. Add a 2-pixel SIMD tail to avoid `row8`'s scalar-tail regression at 48×32.
2. **Inline row kernels into `shrink`:** Eliminates ~13% per-row call overhead (`paired/tuned` at 48×32).
3. **Hoist slice checks:** Prove row bounds once per level via `requires`/invariants instead of per-row `tail`/`take` slicing.
4. **Strip-mine levels 1–4:** Fuse 16-row strips across all four levels in L1 to cut 1920×1088 memory traffic.
