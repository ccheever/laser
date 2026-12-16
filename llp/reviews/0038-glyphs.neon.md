# LLP 0038, Cached glyphs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cached glyph implementation, two compiler proposals and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Glyphs.NwX8n8/panel/glyphs.txt, SHA-256 b70b5f653241e586976994733110b9de568e379218a451bd1529355551575ee6

### Recommendations
- **LLP 0038 (Cached Glyphs): Revise (keep experimental; block adoption).** Outputs match across tests, but `layout`/`one` regress sharply against shipping and prior Rust, and `walk` gains come from `prior`, not glyph loops.
- **RFC 0038.002 (`f32_to_f64`): Keep (minor revisions).** Semantics fit stored floats, but Pilot test coverage and naming consistency lag.
- **RFC 0038.003 (`SlabView[Record]`): Revise.** Ownership laws are sound, but C header symbol collisions, untested padded layouts, and host type-identity coupling need fixes before stabilizing.

### Critical Objections
- **Correctness & Proofs:** `logical_pen` requires an unreachable `if end>rows.len: break` guard because the checker cannot preserve the RTL bound; termination and equivalence remain unproven. In `0038.002`, compiler tests omit `±Inf` in C and subnormals, `NaN`, and `±Inf` in Pilot. In `0038.003`, `laws.rs` permits mixed-width records (`u8`+`u64`) without emitted C size/alignment `_Static_assert`s; `Glyph`’s 20-byte assertion was hand-written in Rust.
- **Ownership & ABI:** `emit_record_view` uses a prefixed guard (`{prefix}VIEW_{row}`) but emits an *unprefixed* `SlabView_{row}` typedef, causing C collisions across prefixes. `record_views` also scans non-exported locals. Verify second-class view laws reject `SlabView[Record]` in fields and returns, not just parameters.
- **Syntax & Ergonomics:** Reusing `SlabView[T]` for non-IBSL records conflates two layout contracts. `f32_to_f64` clashes with `as_i32` naming. Re-exporting `laser_line::Glyph` breaks `exact_layout::Glyph` nominal identity, and `Positions` forces manual cursor/window management.

### Performance Critique & Outperforming Rust
`section` never benchmarks shipping Rust’s real inline paint loop (`ship`/`prior`/`aligned` all run `matched.rs`), yet K still loses 8/12 `section` inputs (+5% to +52%) while beating `call` on 7/12—isolating FFI call overhead, non-inlining, and `Positions::new` zero-initializing 256 stack bytes (`[0; 64]`) per run. In `layout`/`one`, K regresses 10–25% vs `ship` and 4–6% vs `aligned` due to duplicated cluster-boundary scanning in `fast.rs` and K. In `walk`, K equals `prior`, proving glyph loops add no win.

To beat `aligned` and `ship` while keeping guarantees:
1. Emit C `restrict` on disjoint `SlabView`/`Slice` parameters (justified by K’s loan laws) to unlock vectorization—extending K’s 14–27% long-RTL lead.
2. Fuse boundary detection or return cluster spans so Rust stops re-scanning clusters.
3. Remove `[0; 64]` zeroing (caller-owned slice or `MaybeUninit`), batch runs per FFI call, or enable cross-language LTO inlining.

### Blockers, Conditions & Useful Tests
- **To keep experiment:** Prefix `SlabView_{row}` C typedefs; emit automatic C/Rust layout assertions; add tests for padded mixed-width records, Pilot `±Inf`/subnormal/`NaN`, C strict-IEEE rounding, and non-parameter `SlabView` rejection.
- **To adopt:** Affirmative parity on every primary workload (`layout`, `one`, `full`, corpus) vs `aligned` and `ship`; eliminate duplicate scanning and stack zeroing; prove RTL bounds without redundant guards; resolve `exact_layout::Glyph` compatibility.
