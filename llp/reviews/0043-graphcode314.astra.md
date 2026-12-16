# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode314.txt, SHA-256 595e2e829b7bfacab5359d10f47ba0b295179a84695080f7ba4597cb1ce9fec7

## Findings

**High — Argument evaluation can observe a later edit.** `FnElab::lower_call_expr`, in the `shr_arith` branch, lowers both operands before capturing the first. Unlike ordinary calls, it omits `sequence_before`.

```text
record R:
  v:i32

fn change(edit w:R)->u32:
  w.v=8
  return 1

fn compare(x:R)->bool:
  var w=x
  return shr_arith(w.v,change(edit w:))==2
```

With `R(v:4)`, a deferred field read produces `8 >> 1` instead of `4 >> 1`. This is a pre-existing lowering defect exposed by record comparators. Capture the first operand before lowering the shift count, or use the existing sequencing helper. Test through a forwarded operation, including an earlier arithmetic failure that must precede the edit.

**Medium — Lean can report an approval that was never applied.** In `lean_mask.rs`, `CageLoad` and `CageStoreBarrier` enter `owned`, but their flags are unconditionally staged as false. The new counts nevertheless include any corresponding approval.

Repro with a one-site function and an otherwise consistent mask approving that site. `apply_sites` accepts it and reports one approval and zero residuals while retaining the runtime check.

Reject approvals for intrinsically runtime-checked sites during validation. Add a regression asserting rejection and unchanged flags. This is an attribution defect, not demonstrated removal of a required check.

**Medium — Public Rust IR construction is source-incompatible.** Adding `operation` to `IrFunction` breaks existing external struct literals and exhaustive destructuring. The compatibility wrappers preserve the verifier entry points but do not address this change.

Recompile a downstream consumer constructing the previous `IrFunction` shape. Preserve that shape through separate provenance metadata if compatibility is required, or explicitly version the IR API change and provide a supported constructor.

**Low — Warning-only diagnostics suppress required template errors.** `finish_instances` uses `self.diags.is_empty()`, while `elaborate_fn` compares diagnostic lengths. A warning alone can suppress the unused-template or missing-invocation diagnostic. Check for `Severity::Error` globally and within the newly added diagnostic range respectively. Exercise both cases with a warning-only diagnostic.

## Ownership and verification

I found no additional demonstrable forwarding or nominal-record identity error in the supplied changes. The iterative closure, concrete target binding, SCC checks and staged mask application are consistent with the intended design.

The packet omits the implementation of `sizes::order_functions` and the resulting heap code. I cannot independently establish loan-group remapping or exact heap equivalence. The supplied snapshot test also lacks an explicit native executable run. Add a two-target test with distinct loan groups, reversed discovery order, a narrowing helper and an edit followed by failure.

## Rust comparison and performance

The 59 passing tests and comparator mutations establish useful correctness evidence. They establish no performance parity. The additional sorting residual deserves separate attribution regardless of the nine-site module improvement.

- Compare against optimized Rust generic comparators with equivalent static specialization, hand duplication, flag dispatch and shipping Rust where different.
- Measure paired section and integrated timings, uncertainty, peak workspace, stack usage and generated code size. Preserve identical failure behavior and complete workspace contents.
- Inline specialized comparators and forwarding wrappers. Scalarize Copy records where mutation analysis permits, retaining snapshots across intervening edits.
- Use proved heap-index and capacity invariants to eliminate redundant checks. Investigate the sorting residual by holding unrelated function order constant and measuring its execution frequency.
- Reduce compiler memory overhead by staging only flag assignments that actually change, retaining atomic mask validation.

**Review scope:** Independent static review of the supplied packet only. No execution, edits or ratification.
