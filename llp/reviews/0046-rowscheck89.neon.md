# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscheck89.txt, SHA-256 e8bf434a7c6714948bfb790604f9e3a890085e15fe2fa5ffbf58612dfc66fbab

### Review (No Ratification)

**Necessary Revisions**

1. **Lean theorem (`RegionFields.lean`, `RegionBlocks.lean`):**
   - `RowAddresses` takes `((pc,t) ∈ ix.walks → i < run.reg t.cap path ∧ group ∣ i)` as an assumption (`step`), so `exactAt` proves nothing for walk-indexed accesses (`defs`/`uses`/`incoming`/`after` are absent from `ix.columns`, where `Run.walkIndex` applies).
   - `exactRows` never proves `t.root` or `t.cap` are unmodified across the image (unlike Rust `rows.rs`), nor connects `readsRoot` to the verified decoder (`plain w` returns `false` without semantic proof).

2. **Timed `check_local` probe (`packed_probe.c`):**
   - Exercises `check_local` with `observe=0`, but omits `u32`-truncating `graph.len` (`v[0] ≥ 2^32`), odd `edges.len`, unaligned bases, and `incoming` (`ptr[4]`) overlapping read-only slices.

3. **Workloads, representation & fallbacks (`packed_pairs.rs`):**
   - No timing results are in this packet—only memory and audit counts.
   - Mini (65/66 narrow) and Dashboard (46/47) each have only one wide function and zero mid-build `attempt_low` rejections, leaving the `choose` full-rebuild fallback unexercised.
   - `attempt_low` zero-allocates full 4-word outputs upfront, then rewrites all `n` 32-byte elements backwards; `mixed` (`live_*`) additionally allocates/shrinks/expands (`102,832 B` vs `71,808 B`).

4. **Rust comparison fairness:**
   - `direct_specialized` and `rows_specialized` pit packed 1-word K (`71,808 B`) against wide 4-word `specialized` Rust (`98,400 B`), confounding representation with codegen.
   - Shipping `original` Rust (`120,560 B`) lacks a narrow path entirely; `direct_rust` (`low_parts::<true>`) is the only fair packed comparison, and it still pays `price()` and slice bounds checks.

**Future Work (How K Can Beat Rust With Same Guarantees)**

- **Codegen (`packed.lsrm`):** Remove the two redundant `add x10, x0, x9, lsl #2` per row (load `a,b` and `start,end` via `ldp`), hoist `v0` `umov`/`ins` out of `handler:`, and extend `reuse fields` to validated `edges` to drop per-edge `tbnz`/`cmp` checks.
- **Entry & representation:** Pass `uses`-nonzero and fresh-zero `incoming`/`after` facts from the checked writer to eliminate `scan:`, and defer 4-word expansion until consumers require >64 registers.
