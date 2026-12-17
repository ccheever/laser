# LLP 0049.012.004, Proof-only reference — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/refcheck125.txt, SHA-256 8420237cc771030ce40d523f4b026ff0f027629e223c4c5d21af1ee581a07342

**No ratification.**

**Compiler re-review (concrete regressions):**
1. **Solo single-provider mixed projection (`providers.rs`):** When `side == Side::Solo` and `providers.len() == 1`, `compose()` skips `provider.fixed` and emits full `provider.script`. An unreached reverse block still leaks `Laser.Reverse` into `caller-model.lean`, re-burning the 45s/65KB replay budget, and omits `"supported":false` from receipts. Store blocks (`stores.is_some()`) also remain in `fixed_declarations` and replay despite being `None`.
   - *Test:* Run `--prove-asm --emit-caller ref.twice` (no `--model-reference`, single mixed reverse+fixed provider); assert `caller.lean` omits `Laser.Reverse.Claim` and replay succeeds within budget.
2. **Pin scope gap (`reference.rs`):** `id` hashes `PIN`, sources, IR hashes, and `m.script`, but excludes imported `LaserCheck.MachineResult` (`.lean`/`.olean`) and `LEAN_PATH`. Changing external model definitions leaves the pin unchanged.
   - *Test:* Shadow or modify `LaserCheck.MachineResult` under the same toolchain; assert `--require-model-reference-id` rejects it (or hash the imported library).

**Rust comparisons & beating Rust:**
`ship` (0.422–0.845) mostly reflects untuned Rust vs tuned Arm64 K. Against tuned Rust (`pair30`/`split`, 0.980–1.022), K is at parity and ~2% slower on `vectors/split`, without absolute timings. To beat tuned Rust with identical guarantees, fuse caller loops into wider multi-record proved-asm kernels to amortize ABI and per-call prefix/bounds guards.
