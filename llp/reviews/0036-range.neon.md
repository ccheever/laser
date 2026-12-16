# LLP 0036.004 checked writes, original trial — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.004.
**Input:** Laser-Ranges.CevLgD/panel/range.txt, SHA-256 d36826732c08b4f724ade80d57b27f7b2db78d8520ea33399bb8fdd4813415b0

**Verdict on diagnostic:** The `probe.py` result is a credible microbenchmark showing per-store `laser_written` and bounds branches drive most of the remaining ASCII offset gap (~29–36% faster on sparse-LF ASCII). However, it tests warm, initialized storage outside the integrated caller and leaves non-ASCII and CSS largely untouched.

**Blockers:** `--guard-ranges` adds a brittle, trusted TypedIR idiom matcher on top of an already-trusted experimental pass, expanding the TCB without Lean coverage of the recognizer or C emitter. Worse, `0036.004` relies on `Vec<usize>`↔`Vec<u64>` round-trips preserving backing identity via Rust stdlib specialization, which is target- and implementation-fragile for reused buffers. Meanwhile, ASCII CSS is already near parity while non-ASCII offsets lag Rust by 17–28%.

**Simpler approaches:** Replace pattern-matched loop recognition with a single checked bulk primitive (e.g., `write_iota(base, count)`) or a general counted-loop check-hoisting pass. A primitive needs one bounds/cursor/overflow check, works in ordinary K, avoids silent optimization cliffs, and keeps the TCB small.

**Ergonomics:** `roots.lsrk` plus `Vec<usize>`/`Vec<u64>` plumbing is far noisier than `roots.clear(); roots.extend(0..b.len())`. Requiring an exact two-statement loop shape makes performance fragile to routine edits.

**Semantics & ownership:** Allowing output-only entries in `0036.003` cleanly avoids fake input borrows, and falling back to the scalar loop preserves exact partial-write and trap semantics. However, `u64`-only output clashes with Exact3's `Vec<usize>` ownership when buffers are reused in place.

**Second producer:** **Do not test `roots` to justify `--guard-ranges`.** It is a trivial two-line fill where FFI and `Vec<usize>` conversion dominate; it is a poor proxy for real K workloads.

**Fair Rust challenge:** Compare K against a one-pass validating Rust control on graphemes (reporting integrated CSS), and—if `roots` is ever measured—benchmark full in-place `Vec<usize>` reuse across small body counts inside `solve`.

**Faster K safely:** Add a checked bulk-range primitive, parameterize output width (`usize`), and target the bigger non-ASCII gap via branch reduction (125 vs 90 branches) and a checked UTF-8 view. **No production adoption; keep Rust.**
