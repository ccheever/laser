# LLP 0038, Reusing font directories — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent follow-up review of the same directory and read experiments. The reply precedes the subsequent alternative implementations.
**Input:** Laser-TableLookup.Up00eO/panel/tablelookup.txt, SHA-256 c74ab80346c82ea2ab072ed03798a2886d56c598209949d643d8118a0f922ca6

**Decisions**
- **(a) Compact directory cache: Revise.** Keep only if redesigned; do not retain the 24-bit offset-packing ABI. Alias deduplication alone gave ~40% of the isolated win, and `load` cuts isolated `queries` 56% vs `previous`, yet integrated layout gains remain unresolved (<0.4% of layout time).
- **(b) Fixed-width read spelling (`load`): Withdraw.** Manual `read_u{16,32}_le` with shift-and-mask byte-swaps is unreadable, error-prone, and relies on fragile backend idiom recognition (as `wide` regressed to four `ldrb`s). Use library big-endian reads instead.

**Rust Comparison Challenge**
`matched` and `optimal` handicap Rust by copying K’s 4-byte `u32` cache, offset caps, repeated header re-reads, and per-probe bounds checks. Idiomatic Rust would store parsed subtable descriptors or slices directly in `CharacterMap` with zero FFI overhead. Even against K-shaped Rust, `load` only ties `queries` while losing `index_queries` (+11–14%; `cmap_order` is ~2.3× slower), `masks` (+31–33%), and `ascii_scan` (+19–77% in `loadonly`). Separate timing runs with shifted baselines (`ship` `captures`: 50.5 ms vs 45.3 ms) invalidate cross-run comparisons; `load` vs `ship` conflates unrelated line and grapheme ports.

**Correctness, Ownership, Proof, and Ergonomics**
- **Ownership/ABI:** `@export_abi cmap_gid` takes an unauthenticated `u32`. Unlike low-byte flags, `ordered > 255` bypasses the directory and jumps to arbitrary even offsets `0..8188`, reading arbitrary bytes as subtable headers if stale or forged. Correctness rests solely on Rust’s private adapter.
- **Proof:** `DirectoryCache.lean` is detached from K, omits `cp`-dependent format-4 skipping and truncation, and trusts native `bv_decide` axioms. K’s `certify` covers only portable safety sites, not decoding equivalence or Exact3 parity (format-12 `u32` overflow still diverges).
- **Limits:** Capping at ≤8 records, ≤2 tables, and even offsets ≤8188 silently degrades on larger fonts; `cmap_ascii` ignores the cache.

**Faster K Without Weaker Guarantees**
Add stdlib `read_u16_be` and `read_u32_be`; validate subtable array bounds once to hoist checks out of `cmap_order`, `lower`, and `cmap_ascii`; cache parsed `(format, count, base)` descriptors; avoid per-call FFI on 20 ns helpers.

**What to Test**
1. One paired run adding idiomatic Rust (parsed descriptors).
2. Fonts with >2 tables, >8 records, odd or >8188 offsets, and low queries per face.
3. Forged `ordered > 255` pointing mid-table, plus explicit format-12 overflow disposition.
