# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowtaste92.txt, SHA-256 7e50f85cdeb8584babfeccc07264616a5b69d22774d4d21249802a08500e7796

**Candid Author Assessment**
[Fact] Authoring `machine arm64` regions feels honest: you control instruction order, registers, and proof obligations against an executable K spec (`gather`, `solve`), with zero silent fallback or assembler-text passthrough.
[Fact] It also feels cramped and brittle. The leaf ABI limits GP registers to `x0..x15` (`register()`), forcing `solve` to spill scalars into NEON (`ins v0.d[0], x14`; `umov`) and recompute `add x10, x0, x9, lsl #2` thrice. Meanwhile, `rows` hardcodes `/ 2` and `/ 4`, rejects fractional byte scales (`size >> bits == 0`), requires `Add(d, root, b, s)` with `d != b`, and whitelists `lsr w7, w7, #0` as a magic normalization.

**Preserve**
[Fact] Keep the executable K body, single typed instruction table, explicit `validated` preconditions, general `rows` relation (no algorithm-specific ops), and hard build errors on unsupported choices.

**Ranked Friction & Risk**
1. **ABI & composition gap (High risk):** No region-to-region calls yet; `packed.py` copies generated methods across units with incompatible side-column lengths.
2. **Incomplete proof propagation (High):** Despite `validated valid(graph:, edges:)`, `solve`'s `handler:` re-checks edge alignment and bounds (`tbnz`, `cmp`, `b.hs`) inside the inner loop.
3. **Register starvation (High):** Limiting GP registers to `x0..x15` forces NEON-lane spilling and redundant address math.
4. **Syntactic brittleness in `rows` (Medium):** Hardcoded divisors, immutable `root`/`cap`, and `d != b` couple assembly style to compiler pattern-matching.

**Everyday Authoring Problem**
[Fact] Adding one live value to `solve`'s `handler:` exhausts `x0..x15`, forcing `v0.d[0..1]` shuttling—and reusing an index register in `add x4, x7, x4, lsl #2` fails `add_rows`'s `d != b` check.

**Boundary Problem**
[Fact] Direct construction cuts peak requested bytes by 27.0% vs wide K, yet still expands both outputs to full-width `Vec<RegSet>` (4×`u64`) for Ibex3's Rust consumers (`emit.rs`, `prepare_module`), paying expansion and dispatch per lookup. Separately, `gather`'s `invalid:` returns `0` while K `gather` returns `0xffffffffffffffff` on length mismatch, relying on `bind_rows` to trap first.

**Challenging Rust Comparisons & Beating Rust**
[Fact] The 11.5–13.1% gap to independently specialized Rust conflates codegen with algorithmic advantages (precomputed facts, skipped passes) and K's output expansion; matched-rep Rust (3.0–3.7% ahead) still avoids K's current boundary tax.
[Hypothesis] K can beat safe Rust with identical guarantees by: (1) propagating `validated` edge facts into inner loops (`handler:`) to erase bounds checks safe Rust must keep; (2) composing `machine` regions with shared validated views and caller-chosen registers; and (3) keeping compact columns unexpanded into K consumers so the 27% memory drop becomes cache-bandwidth speed.
