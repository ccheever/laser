# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46b.txt, SHA-256 7b7125cf83a6009a2f66af25ab2a1b2de7da80009d994ceaace277b2598a9d95

**No ratification. Packet only; nothing was run.**

**Storage trial: fix these first**
- **.001 blocker:** "zero committed rows" plus "prefix preserved" leaves the written extent unknowable. Return the written count separately, and state that END precedes capacity failure so exact-capacity fills succeed.
- **.000 fix:** Instruction has two tail padding bytes with unspecified contents. Compare and checksum field-wise, or name the padding as a field.
- **.001 fix:** the driver's row-per-byte reservation caps input at 53,687,091 bytes. Size with the counting pass.
- **.008:** no blocker.

**Arm64 trial**
- **.002 blocker:** the shown `emit_assembly` runs `validate` on every variant before the architecture filter, and `total` admits any shift, cast and loop. Route fixed bodies to the dedicated validator first. If variable shifts can trap, existing templates share the hole.
- **.004 blocker:** `force_all_checks = true` applies only to assembly builds, so portable and native timings differ in checks. Equalise or report it.
- **.009 fix:** verify the bridge's call resolves to the checked entry, or checked words aren't shown to be executed words.
- **.003 fix:** label source-only words "expected" and reuse the selection validator's code.
- **.006 fix:** test in trusted mode, where no portable body runs, that one length guard reproduces both portable statuses.
- **.005, .007:** no blockers in scope.

**Rust comparisons**
- The 1.44× and 1.47× gaps likely measure ABI shape. K returns a 40-byte row through the stack across a call, then copies it, while matched Rust presumably inlines and writes in place.
- The queue's +23% and −18.8% varied checks and boundaries, so they support no claim.
- Record rustc optimisation level, LTO, panic mode and target CPU. Make the non-inlined comparator `extern "C"` with the identical signature.

**Beating Rust with the same guarantees**
1. Write each row in place through a private out-slot specialisation, removing the stack result and copy.
2. Prove batch guards as loop invariants. If every instruction consumes at least one byte, capacity ≥ remaining bytes removes per-row capacity checks. Likewise `pc + max width ≤ len` removes per-operand checks, leaving a checked tail. Safe Rust depends on the optimiser for both.
3. Exact caller capacity beats `Vec` growth on retained bytes.
