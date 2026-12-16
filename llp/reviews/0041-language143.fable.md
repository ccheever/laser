# LLP 0041, Revised research and three proposals — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language143.txt, SHA-256 67801a5ef33c41c05f2f2b5d57130acbd0789f77b5b4bbcbe106f43e804e03b0

# Review: LLP 0041 and RFCs 0041.000–002

Verdicts cover only the right to run a trial; nothing here supports adoption. I checked the claims against the packet's excerpts only. `stock.py`, the Rust-scan `float.json`, `before.values`, `emit_expr.rs` and `turn.lsrk` are not in the packet, so the 471/322/150 counts and the C-emitter shift claim are unverified.

## LLP 0041
- **Ordering is by ease, not observed cost.** Every recorded loss is ownership or charge ordering, or integrated performance (Drift −24%/−30%, floats +4.9%/+9.1% versus tuned Rust). No RFC addresses those, and none can move Rust parity.
- **No incident is attributed to the constant bug.** The 157 existing `const` declarations were never replayed; count affected ones before ranking this first.
- **The probes are thin.** `probe.sh` pins no compiler hash, only runs `verify`, and cannot produce the quoted native bits. It has no unused-constant, const-to-const confusion, division or Pilot arm.
- **Unreported finding.** `mismatch` fails at line 5 (the return), so `const ITEM: f64=true` was itself accepted.
- **The float evidence does not show sharing.** `geometry.lsrk` holds 29 of the 30 typed locals: 24 are 0, 1, 0.5 or 2, and the five domain values are each used in one function.

## 0041.000 — revise, then trial
1. **Separate strictening from new acceptance.** Byte arithmetic is LSR0114 today; admitting it is a feature. Specify whether the result is `Byte` or `Int`, since the hash lines differ (`u8=` versus `i=`).
2. **Remove the usize subset.** Rejecting `~0` and values above u32 maximum is a breaking policy that settles constant usize while dynamic usize stays unresolved.
3. **Consider one evaluator.** Lower the initializer through the ordinary path and evaluate with Pilot's `eval_binop`, mapping traps to diagnostics. A stricter standalone evaluator is a third semantics that can drift.
4. **Tests:**
   - Exhaustive u8 operand pairs for every operator against the wide oracle, Pilot and native.
   - Signed left shift into the sign bit in generated C.
   - Literals at 2^64 and 2^127 in the lexer.
   - Diagnostic at the declaration span for an unused constant.
   - No LSR0102 cascade at uses of a rejected constant.
   - `Ty::Hole` constants, which adopt the use-site type.
   - A cache version bump.
5. **Add a withdraw threshold.** State the replay breakage that forces revision; "valid existing constant" is currently defined by the new rules.

## 0041.001 — not ready; revise before any trial
1. **Try the cheaper alternative first.** In the excerpt, `literal_operand` covers only integers, so a leading float literal (`0.0+a.x*b.x`) appears to type as f64. Extending it may remove most of those 24 locals without a new constant kind.
2. **Double rounding needs a diagnostic, not documentation.** The cited example is correct: the decimal rounds to the exact binary32 midpoint in binary64, then ties to even. Run all 322 Rust initializers through both conversions and diagnose divergence.
3. **Diagnose nonzero literals that underflow to zero.**
4. **Resolve the Beam contradiction.** One section says "check separately", the other "including Beam public imports"; a float in `ExportedConst.value` reaches every Beam importer.
5. **Compare machine instructions, not bodies.** A local `-0.5` lowers as a unary node and a constant as an immediate. Also test the C text round trip for subnormal and maximum on Wasm and native.
6. **Quantify the keep test:** locals removed in real files, zero instruction difference.

## 0041.002 — may trial; lowest risk and lowest priority
1. **State the real delta.** The existing K hint already names the signature rule. Use a golden test on the original `import_record.json`.
2. **Test the stale-cache case.** The interface hash emits `fn:` for `is_pub || export_abi`. If visibility is not hashed further down, toggling `pub` on an ABI export leaves the hash unchanged while the required diagnostic flips; test a warm toggle both ways.
3. **Make absence indistinguishable.** Missing, private and ABI-only names must be byte-identical in text and JSON, including absent keys, with no near-name suggestions.
4. **Keep private types unnamed.** A public function with a private record in its signature gets category only.
5. **Check scheduling and build time.** Serial and eight-module parallel output must match, with a numeric incremental-build budget.

## What should precede parallel porting
- **Decide dynamic usize.** The type table and Pilot use 64 bits while C uses `size_t`. By the LLP's own criterion this outranks all three RFCs: a silent answer change on 32-bit targets that portable proofs cannot see.
- **Make the handoff ledger and an equal-algorithm Rust harness required artifacts.** The ledger records who publishes, drops, spends and what survives refusal. This targets the failures the ports actually had, and needs no compiler change.

RFC 000 can run alongside both.
