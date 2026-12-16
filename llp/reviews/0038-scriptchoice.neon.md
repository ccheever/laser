# LLP 0038, Ordered script selection — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Scripts.Cts1nv/panel/scriptchoice.txt, SHA-256 79974cd28a7ed2cb59448aac8e7116095e34a0b5cdeb7246e04c1a32980e35a8

**Recommendation: Defer.** Do not adopt; retain only as an experiment while Rust ships. Correctness evidence is strong—six release/Unicode suites and twelve complete output dumps (including fallback ranges and 5×4 width/budget grids) matched—and no language change is proposed, yet preliminary timing shows the packed-row ABI cannot reach parity with direct safe Rust.

**Ergonomics, syntax, and ownership.** K's loops read naturally without syntax extensions, but bit-packing (`value`, `SCR_COMMIT`, `SCR_MULTI`, `offset`, bit-8 close flag) and repetitive defensive guards (`j >= SCR_LIMIT`, `active.len == 0`) add friction solely to help Lean discharge 20 local (648 assembled) `no_alloc`/`no_trap` sites. Ownership is sound: `rows` and `pool` stay stack-local inside synchronous `State::scan`, so mutable borrows never cross `.await` points and future size remains 1,488B (matching `prior`).

**Correctness, refusal, and scheduling.** `script_step` iterates `active` in order, preserving the earlier list's first surviving choice on ties. Inherited-script handling matches Exact3: `Script::Inherited` marks with specific extensions update choices without advancing `committed` (`specific(script(ch))` is false), and bracket-inherited scripts apply only at `j == 0` when `k < state.start && specific(out[k])`. Bounds and malformed rows (`SCR_COMMIT`-only, bad offsets/lengths, `> SCR_LAST`) are rejected with `SCR_BAD`. Two raw-ABI caveats remain: refusal leaves `active` and `rows` partially mutated (safe only because the internal caller asserts), and `1..=SCR_LAST` excludes `Script::Inherited` (177) but neither duplicate pool IDs nor `Common`/`Unknown` if their discriminants lie below `SCR_LAST`. Scheduling is exact: capping `limit` at `work.uninterrupted() + 1` and charging `due_chunk(n - 1)` preserves checkpoint cadence across all 256 balances, 1,184 drops, and 672 scheduled cases.

**Performance and Rust comparison.** In the preliminary five-pair survey, K roughly tracks `aligned` Rust and `forced` (indicating proof-elided checks buy little here), but trails `prior` on closing brackets (`late` +93%, `brackets` +37%) and trails `fused` by up to +79% on `section`/`paid`. Crediting K with removing 640 `Vec` allocations against `ship`/`prior` misattributes a fixed-array `[Script; 23]` win that `fused` achieves in safe Rust. Worse, `fused` artificially inherits K's closing-bracket window breaks; unconstrained safe Rust would widen the gap. To beat Rust while preserving `no_gc`, `fuel`, `no_alloc`, and `no_trap`, K must eliminate the marshalling boundary—reading pinned tables directly, writing `out` in place, and handling closing brackets or multi-segment spans inside an integrated K pass so proof-elided bounds checks actually pay off.

**Smallest high-value corrections and tests.**
1. Stop zero-initializing 768B (`rows`/`pool`) on every `scan` (especially 1-cell closing-bracket windows); fast-path single brackets or initialize only the written prefix.
2. Add raw-ABI tests for duplicate pool/active IDs and `Common`/`Unknown` IDs (reject or explicitly specify), plus a test where a closing bracket's opener sits in the unflushed run (`k >= state.start`).
3. Add an unconstrained safe-Rust arm alongside `fused` before running primary 18-pair measurements.
