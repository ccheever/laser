# LLP 0049.004, Place ordinary K locals — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localfinal111.txt, SHA-256 fc337f52aee7c07dcf5a028ff7d2aafae4d540e508c5cb4081b59df4f7a5f87a

**Code Review (No Ratification)**

- **Return convention:** `stream.rs` cleanly keeps a sole `u64` local return in place when `k == 0` and `body` has no `If`, preventing alternate returns from overwriting it.
- **Input modes & source identities:** `Project::new` enforces `ParamMode::In` on extra `u64` parameters, but never checks the slice `view`'s mode (relying on downstream region checks). `choices` rejects cross-type shadowing and unused pinned locals, yet `Project::new` only deduplicates `u64` names and still burns registers on unpinned unused `u64` locals.
- **CLI:** `region_input.rs`, `verify_cmd/region.rs`, and `test_cmd/native/region.rs` keep `--place-arm64=` and `--listing` opt-in and out of normal builds, gating `test-region` on `--exact-body --caller`.
- **Tests & blockers:** False confidence: extra `In` `u64` parameters, read-only (`stores == 0`) scans, and `k == 0` early exits have zero test coverage. `linked.rs` is `#[ignore]` and hardcodes `braid`'s `(4,6)` pin map for `integrate`. Opt-in blockers remain: only `+%`, `^`, `==0`, 16-bit literals, two-instruction register copies, linear `k-1` prefix checks, and unverified lowering needing per-function Lean proofs.

**Challenging Rust & How K Could Beat It**

Equating 6–7 scalar instructions to `-O` native Rust is misleading (`loops.rs` checks values, not `rustc` assembly, and ignores unrolling/scheduling). Shipping safe Rust already eliminates bounds checks via slice iterators with full language generality and no proof burden.

To beat safe Rust with equal guarantees (no speed claim), K should target what LLVM/safe Rust cannot guarantee: (1) verified, register-pinned private ABIs across calls without `unsafe` asm; (2) proof-carrying `ldp`/`stp`, unrolled, or multi-slice/stencil schedules where LLVM fails bounds/alias elimination; and (3) a once-proved lowering pass replacing per-function Lean proofs.
