# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choosec55.txt, SHA-256 9b6f2fbf2b8472f1b3fa4b23319839b7c8b7e48ad143cca10d8f040fee638b04

### Compiler Code Review of LLP 0046.025 (Ordered by Impact)

1. **Emission policy drift in `emit_portable_blocks` (Actual bug — API level):** `machine/proof.rs` (`emit_portable_blocks`) calls `emit_named_record`/`try_emit_module` directly, bypassing `assembly::render`'s guards (`m.has_errors()`, `opts.header_inline`, `!opts.static_internal`, `opts.guard_loops`, `opts.guard_sums`, `opts.audit_deleted_checks`, `is_valid_symbol_prefix`). CLI defaults in `prove_asm.rs` currently mask this, but the `pub fn` diverges from `emit_proved_assembly`'s standalone contract.
2. **Selected-target `--inline-record` rejection unverified here (Hypothesis):** `emit_proved_assembly` (`assembly.rs`) only checks `record` against `proof.portable()`. Rejecting `--inline-record` on a *selected* assembly function depends on `inline_records::apply_named` (outside this packet) checking `e.asm_bodies`.
3. **Minor CLI/output rough edges (Actual):** `main.rs` maps `--asm-only` to `Some("--prove-asm")`, so non-`build` commands print `--prove-asm is a build option`; `prove_asm.rs` prints `Arm64 model results []` in human output even under `--portable-blocks`.

### Test Sufficiency Challenge (10/10 Pass Is Insufficient)

Passing `selected_words` and `only_blocks` leaves explicit `.025` decision-test requirements unverified:
- **Motivating path untested:** No test selects a private `block inline` record function beside an unselected one, runs the caller, or inspects linked instructions.
- **Portable control unexecuted:** `--portable-blocks` output (`ref/lib.a`) is never linked or run, nor tested with a *valid* `--inline-record` on a disjoint ordinary record.
- **Missing edge/elision coverage:** No test rejects a wrong **dead field** under `--asm-only`, exercises selected vs. unselected views *without* `--force-all-checks` (testing real Lean elision), or executes against independent Rust.

### Challenging Rust Comparisons & How K Can Beat Rust with Equal Guarantees

Comparing micro-selected Arm64 blocks against "matched" and "shipping" Rust conflates orthogonal costs: shipping Rust may carry cold error/formatting overhead, while matched Rust gives LLVM full cross-function range analysis, dead-field elimination, and direct register returns. Conversely, K's `__asm__ volatile` + `memory` clobber + status/out-pointer C bridge blocks Clang scheduling and hides value ranges—making 3-instruction blocks lose to portable K or safe Rust.

To beat safe Rust with the **same guarantees** (no `unsafe`, no unproven assumptions):
1. **Exploit relational Lean proofs Rust cannot express:** Discharge cross-field, non-zero, and table/ROM bounds invariants in Lean so K elides checks safe Rust must retain.
2. **Direct-value returns for proved-total private helpers:** Eliminate the `uint32_t` status + `*out_ret` ABI internally so Clang propagates ranges and DCEs unused fields.
3. **Verify coarser SIMD/loop kernels, not 3-instruction islands:** Pay the asm-barrier cost only where LLVM fails to auto-vectorize safe Rust (e.g., 16–64B NEON scan/decode kernels).
