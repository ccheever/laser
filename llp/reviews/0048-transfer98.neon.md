# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer98.txt, SHA-256 2ef037c971af6dcc03a4dac1f879cab1bb5cc5387f0fdef917b46395ced23742

**LLP 0048.004 — Keep (scoped).** Independent authoring proved zero-cost extraction: `packed` and `flat` emitted identical 14-word hashes, and alias/edit rejections worked. Limits: text-duplicating inlining only; no calls, scalar state, or scratch.

**LLP 0048.005 — Revise.** Typed halving and Lean-checked lane maps are sound, but two flaws remain: (1) hand-supplying raw `#0x...` base words duplicates map specs; (2) performance fails its parity rule (upper bound >1). Against Rust `neon`, stereo loses at 7 (~2.7x), 263 (~1.07–1.29x), and 1024 (~1.04x); `packed` tiles lose at aligned 8/63 (~1.34–1.44x) and offset 63 (~1.06x), while `tile` hits ~1.83x at offset 4096.

**Rust comparison challenge.** Benchmarks compare a checked K wrapper against `#[inline(never)]` Rust on unpinned hardware, omitting an inlined, shipping Rust baseline. Rust `neon` also uses `LD4` (missing in K) and LLVM loop scheduling/unrolling.

**Beating Rust & next step.** With equal guarantees, K can beat shipping Rust by proving whole-loop and ABI contracts in Lean (beyond 6-word slices) to elide wrapper checks while supporting optimal unrolled schedules. **Next general step:** infer `perm` encodings from lane maps and add verified structured loads/stores (`LD2`–`LD4`/`ST2`–`ST4`) alongside whole-loop contract proofs.
