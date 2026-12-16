# LLP 0041, Final four proposals — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language144.txt, SHA-256 20b7c11f0f9897a60a6d4acd872c43ffc543b26f209dae91c73fbd9063e6924c

## LLP 0041 — Independent design review

**Verdict: Revise and proceed with bounded trials.** Prioritize .000 and .003 together, followed by .002. Make .001 conditional on reliable access to literal spellings. None warrants production adoption on this evidence.

The native probes establish observable incorrect results despite successful verification. The zero Lean sites explain why successful certification provides little assurance here. The width counterexample independently establishes a portability defect. The authoring counts support experimentation but establish neither productivity gains nor the relative priority of ergonomics changes.

### 0041.000 — Constant checks

**Proceed. Correctness blocker for parallel porting.**

- Consolidate the final rules into one normative specification. Earlier byte arithmetic and portable `usize` proposals contradict the final scope.
- Define compound shift-count typing precisely. Test parentheses around a differently typed named count, negative counts, counts exceeding `u32`, and intermediate overflow inside the count. Validate before narrowing.
- Use an independent arbitrary-precision oracle for checked and wrapping operations. Include `u64::MAX * u64::MAX`, signed minimum division and remainder, double negation, cancellation, and signed left shifts crossing the sign bit.
- Compare folded values against equivalent dynamic Pilot and native operations throughout their shared domain. Explicitly test intentional differences outside it.
- Require declaration-site failures without cascading unknown-name or generic errors, including imported aliases and unused declarations.

Keep only after independently classifying the 157 declarations, replaying warm caches and confirming unchanged valid hashes and generated bodies. The original count alone cannot establish validity.

### 0041.001 — Named floating literals

**Revise before trial. The final spelling policy has an implementation prerequisite.**

The supplied `Expr::Float` contains an already rounded binary64 value. That value alone cannot distinguish the disputed decimal from an exact midpoint or a tiny nonzero spelling from zero. Preserve or reliably recover the original token, including exponent and separator handling. Otherwise defer this feature.

Test exact midpoints and adjacent decimals, both signs, minimum subnormals, underflow through binary64, maximum finite values, negative-zero aliases, Beam imports and private/public hash invalidation. Compare bits against independently rounded decimals and accepted contextual locals on both targets. Reject unsupported contract uses explicitly.

Record rejection rates across the 322 initializers. CELL demonstrates genuine reuse. FIELD’s supplied uses could share one local. Require demonstrated cross-function editing benefits and unchanged runtime instructions. Withdraw if spelling recovery compromises build cost or reliability.

### 0041.002 — Restricted imports

**Proceed with privacy conditions.**

The existing filter clears aggregate maps but leaves `record_names` and `sum_names` visible in the interface structure. Audit those paths. Exported aggregate metadata shown here lacks explicit source visibility. Use authoritative provider declarations or retain generic diagnostics.

Test a public ABI-exported function becoming private while retaining its ABI export. The shown interface hashing condition may preserve its digest. Require fresh visibility evidence despite unchanged hashes, identical missing/private output, and no stale explanation. Check secondary LSR0202 and unresolved-use diagnostics alongside LSR0203. Withdraw any detail that leaks private information or changes acceptance.

### 0041.003 — Portable width

**Proceed. Blocking explicit `usize` is justified.**

A constants-only restriction leaves dynamic arithmetic broken. Equal storage width also fails to guarantee C pointer compatibility.

Audit inferred values, imported metadata, aliases, nested types and generated bindings for resolver bypasses. Execute repaired dynamic arithmetic and constant returns on Arm64 and Wasm32. Test checked host conversions at `2³²−1` and `2³²`, including refusal without publication. Document external migration and ABI changes. Reopen target-dependent semantics if genuine consumers emerge.

### Before parallel work

Prioritize executable per-subsystem publication, ownership and charge traces. Flex’s unknown post-trap charge remains a stronger integration risk than duplicated literals.

Benchmark equivalent optimized Rust and shipping Rust separately, pairing kernel and integrated measurements with uncertainty, tail latency, memory and incremental build costs. Investigate boundary crossings and materialization first. Faster isolated arithmetic and instruction-count similarity have already failed to predict integrated parity. Continue experiments with unresolved gaps recorded and Rust retained.
