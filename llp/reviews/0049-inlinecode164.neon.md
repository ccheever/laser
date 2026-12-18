# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinecode164.txt, SHA-256 8f1568b238a0bfdf8c205271640a912b546a4b49b38501b7187604b3b876f7fe

**Blocking & Correctness Issues**
- **Public vs. inspected flag gap:** `Entry::parse` runs `FrameCheck` but ignores `entering()`/`kills()`/`exports()`. Currently masked because public entries lack flag-setting ops (failing as unused `nzcv`), any future public comparison op would silently bypass flag isolation.
- **Pre-expansion limit:** `Body::parse` only enforces the 256 KiB source cap when `"inline fn "` is present, unlike `Plan::parse`.
- **Argument splitting:** `Helper::bind` splits on `,`, which breaks multi-argument constant expressions (e.g., `stride(a,b)`).
- **Local Lean handoff:** `PrefixCall.lean` hardcodes PCs `40`/`47` and proves only a 14-word scalar slice; `fit` has no production selection or loop proof. Stale `prior` is caught only by `Carry.lean`'s explicit `actual = first.d` check.

**Discriminating Tests**
1. Public `Entry::parse` with `sets`/`clobber nzcv` (guard against silent acceptance if public flags arrive).
2. Nested `out` passed to an inner `edit` (must reject read-before-write).
3. `comptime if` helper where only one arm writes `out`, with both arms instantiated across calls.
4. >256 KiB source without `inline fn` in `Entry::parse`.

**Rust Comparisons & Speed**
Zero word changes yield zero speedup; carrying forward prior Rust losses is honest but leaves the gap unaddressed. Preserving guarantees, use verified inline helpers to emit an alignment prefix before wide `stp` clears, or shorten `fit`'s scalar-to-NEON dependency chain and re-discharge `PrefixCall` at the new PCs.
