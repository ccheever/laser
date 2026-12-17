# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscode89.txt, SHA-256 6b28ec4811dab49584a1f900d8855eef93c621d98e2736b1d6638c9c795db9e8

**Correctness, Ownership & Evidence Boundaries**
1. **Unverified timed entry guard:** `bind_rows` is emitted into `bind_frame()` (`trial.rs`), and `rows_tests.rs` only probes `bind_frame()`. In `caller_bench.c` (`LOCAL_ENTRY`), the timed path calls `check_local(&local, sizes)` and skips `bind_frame()` when `observe == 0`. Because `check_local` is absent from this packet, row-extent enforcement on the timed path is unverified.
2. **Brittle ownership & regressions:** `packed.py` splices `unsafe fn packed` into `authored.rs` and mutates `write_graph` into `classify` via string replacement, weakening ownership of the `View` FFI boundary. `project()` silently drops high-word cases without asserting a minimum retained count.
3. **Hot-loop waste:** `packed.lsrm` loads `[x10, #8]` into `w11, w12`, immediately overwrites `w12`, reloads `[x14, #8]` at `kill:`, and spills scalars through `v0.d[0]`/`v0.d[1]`.

**Lean & Language Gaps (and Corrections)**
1. **Unconnected proof:** `exactRows` (`RegionBlocks.lean`) is conjoined as a raw `Bool` in `theorem checked`; neither `exactRows` nor `rowAddress` is linked to `Covered` or a soundness theorem proving exact element addressing.
2. **Unscaled-use hole:** Unlike Rust (`rows.rs`), `exactRows` only constrains `scaled` instructions with `src w == t.root`, missing unscaled loads/copies from `t.root`. The only Lean negative test is `#[ignore]`.
3. **Corrections:** Prove `exactRows` implies exact element addressing within `Covered`; ban unscaled `t.root` reads in `exactRows`; verify `bind_rows` inside `check_local`; and lift `rows ... = wN / k` from `.lsrm` directives into K slice-length contracts instead of string-splicing `.lsrk`.

**Experimental Fairness & Challenging Rust Comparisons**
`dispatch` (`packed_pairs.rs`) allocates 4-word `Vec<Row>`s in `classify`, then reallocates to `shrink` inputs and `expand` outputs—distorting integrated comparisons. Meanwhile, `live_specialized` and `live_original` are not in this packet and appear to stay 4-word, whereas `live_rust` (`low::<true>`) pays `shrink`/`expand`, `price()`, and per-index bounds checks. A fair comparison needs a 1-word specialized Rust control that allocates narrow buffers directly, alongside the wide baselines.

**How K Could Beat Rust with the Same Guarantees**
- Check `f.meta.num_regs <= 64` *before* construction to allocate 1-word `defs`/`uses` directly, avoiding `shrink`/`expand` (and keeping outputs compact if the caller permits).
- Remove the duplicate `[x10, #8]` load and `v0` `ins`/`umov` traffic in `packed.lsrm`, and split a handler-free inner loop.
- Once `exactRows` is proved sound and `check_local` checks `bind_rows`, K can match safe Rust's guarantees while eliminating per-access bounds checks on `incoming[a/4]`, `incoming[b/4]`, `incoming[h/4]`, and `edges[start/2..end/2]`.
