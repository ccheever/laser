# LLP 0045, Ibex3 in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portlang02.txt, SHA-256 3812d2b59bf8223f1a0fd3fa9a38295a430cd26e64582a5d3f0f9dc41f7ff74c

**Direction check (no ratification):** The revisions rightly expand sugar before guard classification, restrict `window` to pure tokens, and keep byte-table chunks unstrided. Remaining blockers and minimal resolves:

- **0045.000.000 (`in`):** Expanding `x in (A,B)` to `(x==A or x==B)` before `value()` avoids `has_reads` mistaking `in (` for a call, but `guarded_terms` flattens `or` via `ungroup`, so a wide `in` inside an `or` chain can exhaust `self.remaining`. *Resolve:* Keep expanded `in` as one guard term in `or` chains or verify fallback at the guard-budget limit.
- **0045.000.001 (bounds):** Expanding `a<=x<=b` to `(x>=a and x<=b)` flattens into two `and` guard slots (matching manual code). *Resolve:* Test tight guard budgets and leading `not` precedence.
- **0045.000.002 (`window`):** Isolated trial only; withdraw unless convincingly better. Two positional `u32`s invite `start/end` swaps. *Resolve:* Compare labelled args (`argument()` already parses `key: value`) against `.tail(start).take(n)`, and withdraw if savings rely on hiding argument meaning.
- **0045.000.003 (byte rows):** Fixed-length escapes in `byte_literal` make interior joining sound, but collapsing physical rows into one Beam line can skew `SourceMap`. *Resolve:* Attribute chunk errors to physical lines and the joined constant to the declaration line.

**Rust baseline challenge & beating Rust:** Shipping Rust benefits from inlining, LTO, and unchecked release arithmetic, while K pays a per-instruction `@export_abi` boundary, 40-byte struct zeroing/copying, and unelided checks. Add an `extern "C"` plus checked-arithmetic Rust control. With identical safety guarantees, K can beat Rust by: (1) batching decode/walk loops inside K to amortize ABI overhead, (2) using K’s verifier proofs to elide redundant bounds checks (`TABLE` via `u8<<1`; `bytes` via `n<=code.len-start`) that safe Rust’s LLVM retains, and (3) enabling cross-language LTO.
