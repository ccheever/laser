# LLP 0047.010.002, Machine results — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer104.txt, SHA-256 8496241714393b2b2ad67e87e845b93aede16aca50e6306152d999d87ddfafdf

**Not ratified. Static read of this packet only; nothing was run.**

**Theorem scope**
- **Contradiction:** "exact ordered sequence of store addresses" rejects the swapped-`stp` reordering you require to succeed, and gives control and variant different theorems. State final memory as a function of pre-state; make the store trace a secondary lemma.
- **Unsupported premise:** the skip is sound only if `incoming = after ∪ uses` at pass ≥ 2, with "first pass" meaning `x10 == 1`. `x10` is set in `clean`/`pass`, outside both segments. Add a row-indexed invariant across `latch`; it needs only "pass one wrote every row", not the scan.
- **Frame:** `commit` now reads `x10` and clobbers `x9`, `v20`, NZCV.

**Decisive mutations**
- `clean: mov x10, #1`: both segment theorems still check; only replay notices.
- Sinking `orr v0/v1` into `save` must fail (carry).
- Sinking `orr v2/v3` into `save` must pass (equivalent).

**Controls**
- Add a test-but-always-store arm, separating predicate cost from store savings.
- Record skip fraction per app, observer only.
- Disassemble the Rust store-suppressing control; LLVM may if-convert it.
- The conditional's step bound is 9,961,789 of 10,000,000. Budget chose the reordering, which confounds attribution.

**Rust comparisons**
- **Optimized:** the packet says Rust already suppresses stores and handles pass one separately. K's variant is catch-up with a per-row pass test. Keep free-schedule tuned Rust as the headline.
- **Shipping:** "original" returns only the final result, retains symbols and is LTO-linked into the harness. That is not what ships.

**Beating Rust, same guarantees**
- Use a one-branch zero test (`umaxv s20, v20.4s` + `fmov`), and fold pass one into a mask.
- Prove skip-recompute plus suppression together. Safe Rust pays per-row bounds checks that `validated` discharges once.
