# LLP 0049.017.012.000, Selecting values across decisions — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/flagcode228.txt, SHA-256 d914543723f1a47cc11788a8ad5001c92f04898f084d94801e8d46054bd4237b

**Acceptance blockers**

1. `decision::State::leave` relies on innermost-first `row.calls` ordering and `ordinal == 0` identifying taken exits. The implementation looks consistent with the supplied expansion contracts. Require rejection tests for an inner clobber under an outer export, an early exit before definition, and a join with only one defined predecessor. Include a taken exit targeting the physical fallthrough address.
2. `compareLow` establishes the W comparison law, but neither displayed equivalence theorem explicitly consumes it. Confirm the existing projection argument covers the new condition and selected value with arbitrary upper halves. Test equal low words with unequal upper halves, destination aliasing, and opposite-polarity selects after overwriting both comparison registers.
3. Require independent encoding fixtures and single-field mutations covering CSINC, CSINV, CMN, shifted forms, X width, prohibited registers and unsupported conditions. The Rust encoder and Lean decoder agree by inspection. Agreement alone cannot exclude a shared encoding mistake.

**Other findings**

The shared transformer captures operands before replacement, checks both sources, splits once per definition and resets on comparison. Both loop walks start unset. The physical path walk separately enforces helper lifetimes. I found no definite correctness defect in those changes.

`E.combine_eval` justifies the neutral identities, including OR with zero beyond the stated examples. Prefer explicitly enumerating supported operators to make future extensions easier to audit. No clock-gate changes appear in the packet.

**Rust comparison**

Disabling vectorization alone does not establish a matched scalar control. Inspect unrolling, accumulator count, branch lowering and bounds checks. Retain unrestricted optimized Rust as the primary comparison. No shipping counterpart exists.

Prioritize contribution selection because it removes CSEL from the accumulator recurrence. Subsequently test independent partial sums with proved wrapping reassociation, preserved read order and exact tails. Require paired reader, writer and chain measurements across distributions, uncertainty, memory and proof costs.

No ratification.
