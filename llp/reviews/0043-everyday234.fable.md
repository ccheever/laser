# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday234.txt, SHA-256 c4b9d34619318c5b1edbe50196fd6650e8d25f1721a81773f2981ca56f7fac5e

Not ratified.

- **000** Rust `wrapping_mul` on wasm32 may itself call `__multi3`, so the oracle can resolve to the helper under test; run it natively. Result convention (sret vs. multivalue) is unpinned. Faster: a dedicated 64×64→128 for the high-word case. Withdraw on any convention mismatch.
- **001** "Each exit proves what survives" contradicts "retain existing exit construction." Check zero-trip and break exits for tag-derived facts. Rust control must index, not iterate. Faster: one hoisted preheader check. Withdraw exit facts first.
- **002** Where parameter u32 hypotheses originate is unstated; if from typing, that is the forbidden annotation. Check the Lean derivation at entry. Rust control needs `checked_add`; confirm K's check is actually deleted. Withdraw parameters.
- **003** The original loop is inline, so the assignment rule may miss it. Input-range hypotheses look redundant for the remainder bound. Rust control: slice, not fixed array. Faster: mask for power-of-two divisors. Withdraw if clients need inline.
- **004** Trap propagation through Rust frames (unwind vs. status) and zero-length pointer validity are unspecified. Test both with a live `&mut`. Faster: register-passed pointer and length. Withdraw edit, keep read.
- **005** Observations contradict the starting pair; the rejected DashPiece field is unexplained. Run complete-source removal first. Rust control: `repr(C)`. Faster: scalarize private records. Withdraw the import-format change.
- **014** Opaque `q.count` means `offer` cannot certify its guarded store; Rust elides that check. Faster: guard and index a local snapshot. Check Pilot detach against native on a mid-store trap. Withdraw lending; keep value operations.
