# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkcode60.txt, SHA-256 8e08237498a903baf5153fc6bad9b8db2cd85096981bd7381f296e1c695b767b

**P1 — Handicapped Rust baselines (`walk_graph.rs`, `walk.py`, `walk.rs`)**
- `flow::solve` lacks a single-successor/no-exception fast path, uses K-tailored word offsets (`t/4`, `lo/2`) instead of row indices, and indexes five separate `Vec`s without length-equality bindings in `prepared` (inhibiting bounds-check elision).
- `REPLACE` forces flat Rust variants to re-collect `Vec<[u64;4]>` into `Vec<RegSet>`, imposing K's conversion cost on Rust; shipping `control` allocates per-instruction `exc_targets` `Vec`s.
- `kexact` is never compared against `carried` or a fast-path Rust solver; `inspect()` omits Rust disassembly, branch, and spill counts.
- **Fix:** Add a zero-conversion `RegSet` Rust baseline with row indices, a single-successor fast path, and slice-length bindings; compare `kexact` against it and report Rust `llvm-objdump` counts.

**P2 — Timing dilution and granularity (`walk.rs`, `pairs::pair`)**
- `repeat()` runs `c.fill([0;4])` inside the timed closure, adding a constant floor that biases `rows_*` ratios toward 1.0.
- `rounds=2` for `live_`/`analysis_`/`emit_` with one warm-up and integer-truncated `ns` risks measurement noise; `walk.py` prints `flat` memory under label `"K"`.
- **Fix:** Exclude or separately report buffer zeroing; increase warm-up/rounds; print `kexact`/`kcarry` memory explicitly.

**P3 — How K can beat optimized Rust with identical guarantees (`walk.lsrk`)**
- `changed()` returns 6 scalars via `umov` (cross-domain NEON→GPR stalls), leaving 4 scalar `uses` loads/ORs, 8 scalar stores, 3 `tail` prefix guards, and up to 16 scalar bounds checks per fast-path row.
- **Fix:** (1) Fold `uses` OR and verified `stp` result stores (0046.035) into the inline block, cutting `umov`s to 1–2 and replacing scalar accesses/checks with `ldp`/`stp` + prefix guards; (2) fuse `carry` with the SIMD block on fallthroughs (>81% of transfers), eliminating `incoming.tail(a)` load and guard; (3) propagate entry length equalities (`defs.len==n`, etc.) to elide `i..i+3` checks while preserving checked indexing.

**P4 — Missing controls (`walk_checks.rs`, `domain.py`, `direct.rs`)**
- Lean EOR decoding, `projection`, and folded-zero theorem are sound, but `walk_checks.rs` omits: `limit==u64::MAX` returning `ALL`, `limit==0` on invalid input (must return `ALL`), `end<edges.len()*2`, and `next<end`.
- `domain.py` checks only `d[0]` for EOR (not `d[1]`); no test verifies scalar `eor` preservation.
- **Fix:** Add these cases to `walk_checks.rs`, `domain.py`, and `direct.rs`.
