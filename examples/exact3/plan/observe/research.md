# Plan observation in K

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language
**Author:** Codex
**Date:** 2026-12-15

[observed] Snapshot 002 provides byte escaping and UTF-8 validation.
The first 14 Rust quote vectors pass all three arms. Skipping emission
fails all 14. See evidence.json. Retain Rust throughout this experiment.

[inferred] Use the existing output loan with length or refusal. Measure
appending escaped Unicode text from an empty destination with reusable
storage, including the Rust ABI conversion. Alternate order across 15
samples, compare medians and paired quartiles with a second Rust timing.
Report memory separately. No adoption claim from this baseline.

[observed] The explicit preorder stack preserves option nodes, IEEE bits,
finite decimal grammar, string enums, list limits and ordered record fields.
The bridge flattens Plan rows into columns until the plan owner publishes
its APIs. vendor/plan/types.lsrk is unchanged. No enum, nested record or
slice-bearing row here qualifies for the new integer-only record import.
The scratch join strips import and export directives from vendored inputs.
The empty digest and a shared record graph matched Rust. Digest scratch
stores 33 bytes per type and a reusable suffix of the schema transcript.
The capture carries one plan row plus 61 cases. The 2 MiB refusal uses
a length in the vector and the actual oversized string in integration.
Four short option reads trapped before adding eq_at length checks. Lean
rejected computed loop bounds until the values were bound to locals.

[observed] oracle/bench.csv gives 15 pairs of 50,000 operations. Median
40.67 ns Rust and 77.81 ns K, paired +92.0% with quartiles +90.5% and
+93.8%. Rust repeat quartiles −1.29% to +0.01%. Both use a 128-byte
String, K also uses 128 bytes of staging and Clang reports 48 and 112
bytes for the quote wrapper and body. K validates both input and output
across this ABI. This excludes Plan packing and adapter allocation.
No evidence of parity. A follow-up should profile packing and reuse
storage before considering language changes. Keep K unchanged.

[observed] Initial contract-difftest result was 98 passed, 10 ignored,
four failed. The module, polled module and unanswered module tests report
`package ... is declared in an enclosing package.json but not installed`
for @fixture/location and @fixture/motion. The other failure reports
`not suggested without existing block: caltrain: chooseScheme writes only none`.
No installs in this lane. No independent assessment. Astra, Fable and
Neon seats remain open under the lane fence.

The same four failures reproduced with stock Rust. Additional dependent
attempts stopped at an engine fixture missing Links.clipboard and the
Apple source limits on Swift lines and static state. See lane BLOCKERS.md.
No successful integrated dependent suite yet.

[observed] Also tried exact-session-verify with a prebuilt CLI. Its
unmodified tests gave 114 passed, six failed, 16 ignored. Two reports
expected a different number of held claims. The remaining failures
involved a missing value, a static inventory, retired syntax and a
missing Notes guard. See lane BLOCKERS.md for locations. This attempt
did not establish whether the observation port affected the failures.
The reproducible gate remains contract-difftest.

[observed] The portable rerun has 101 differential and 101 wasm tests.
It adds the precise byte boundary, a schema exceeding 64 nested levels,
Unicode error cases and finite decimal extremes. Seven mutations are
caught. The three crate tests still pass. The 98 passes and four
failures in contract-difftest are unchanged. The newer Plan value owner
uses Arena records. This slice adapter cannot share them on wasm32.

[observed] After the coordinator merge the declaration and call audit
passed for both flattened units. All seven eq_at calls use literal
needles. Decimal literals operate on f64, including the explicit percent
conversion. The 101 tests, seven seed refusals, three crate passes and
four dependent failures reproduced. Native record imports cannot replace
the join of callable helpers and the wasm32 shared source.

[observed] Also tried the full contract package as a dependent. Seven
targets failed in that run. The compile budget, stack depth and plan
fixture failures and missing doctest crates prevent a passing suite.
It shared a Cargo target directory with the other overlays, so the
doctest linkage errors need separate reproduction. No stock comparison
for this additional suite. Keep the independently reproduced stock
and candidate contract-difftest counts as the gate.
