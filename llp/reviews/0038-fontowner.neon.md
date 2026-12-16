# LLP 0038, Font coverage cache — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the first implementation, research draft and measurements. Each reviewer received the same packet.
**Input:** Laser-FontOwner.ezTWAr/panel/fontowner.txt, SHA-256 e5cd5ee4f6c07cebb317ed3fdd2a071efc8a2aa60176f41a5dcdf7491b936f27

**Decisions (no adoption or ratification):**
- **K owning lazy state:** **Revise.**
- **32-slot glyph cache:** **Withdraw.**

**Research & Performance:** `research.md` honestly scopes proof limits and sets an integrated-win gate, which glyph caching fails: `owner` adds 128B per `Face` (216→344B) yet is `open` against `empty` and `kbase` on all four integrated jobs. Worse, 32 slots was tuned on the same trace used for benchmarking. `empty` saves 8B per `Face` and matches `kbase` on integrated jobs, but moving `has_mask` across FFI regresses `warm_masks` by +123% and trails `rustempty` by 22–30% on `queries`, `masks`, and `collision`.

**Ergonomics, Syntax & Ownership:** `Face::character_map()` cleanly unifies reset paths, eliminating stale-mask drift. K syntax is readable, though `Coverage` requires three booleans (relying on Rust zero-init) where Rust uses nested `Option`, and `i>=slots.len` is a verifier workaround. Ownership remains split: Rust enforces `CfData`-to-state pairing via private fields, since K cannot prevent stale-state reuse (shown by the stale-42 negative control).

**Correctness & Verification:** Differential testing (6,144 tables, 92,160 queries, 19 dumps, mock `CfData` drops) is strong. `verify.json` (46/46 Lean sites, `assembly_verified: false`) certifies only portable-K `no_alloc`/`no_trap`, not functional equivalence, native codegen, or lifetime pairing.

**Challenging Rust Comparisons:**
- *Shipping Rust (`shipbase`):* Conflates algorithms with language; `shipbase` lacks `cmap_order` binary search and caching (-98% section wins), and integrated wins (-10–11%) reflect the K text engine (`owner` vs `kbase` is `open`).
- *Equivalent Rust (`matched`/`rustempty`):* Advantages Rust via inlining (zero FFI tax on `warm_masks` and per-char calls), and `matched` skips re-reading format-12 `end` after binary search while K re-reads `range_end`.

**Path Forward & Retest:** To beat equivalent Rust while preserving `no_trap`, batch scalar/string queries across FFI, eliminate redundant `fast`-path `range_end` reads, and hoist subtable bounds checks once per subtable. **Most important retest:** an unseen out-of-sample trace with equalized/batched call boundaries and high face counts to expose inline memory cost.

**Language Changes:** None justified.
