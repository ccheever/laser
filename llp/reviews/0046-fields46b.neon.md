# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fields46b.txt, SHA-256 a1757584963afba53768d1d12f61cb003efb9d8d38f51e079ab6f3108d2effdc

**Blocker 1: Unverified source-to-asm correspondence.**
Both RFCs verify portable K only; offline Lean sample proofs leave portable equivalence assumed. Sampling against Rust cannot close this trust gap for arbitrary blocks (`subs` carry inversion, aliasing, `adds` overflow), whereas shipping Rust lowers one checked source directly to `ubfx`, `ror`, and `csel` without a manual asm trust boundary. Also, `validate()` permits mid-body `Return` via `body.iter().all(scalar)`, breaking 0046.014’s return-free prefix.
**Remedy:** Reject non-final `Return` in `validate()`, and lower the restricted K IR plus admitted machine ops to Lean for per-block equivalence proofs.

**Blocker 2: Fixed-register `volatile` asm cannot beat LLVM.**
`register_block` pins `x0..xN` inside `__asm__ volatile`, blocking scheduling, CSE, and register allocation even when inlined, so shipping Rust wins by default.
**Remedy:** Emit pure, register-allocated IR ops instead of pinned `volatile` asm. K can beat Rust with equal guarantees by using proof-discharged bounds and totality to fuse check-free decode and select loops without `unsafe`.
