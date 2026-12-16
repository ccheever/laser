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

## Compiler 378c10b8 and Rust 1.100.1

[observed] The flattened source and generated tests passed the call,
declaration, needle and local storage audit. The flagged decimal
expressions operate on f64. The standalone build with an absent Rust
tree passed on native64 and wasm32. Lean approved 872 sites and kept
615 residual checks per target. All 115 vectors and three private tests
passed on optimized native, forced sanitizers, Pilot and wasm32. All
seven targeted changes failed. The adapter passed three crate tests.
Stock and adapted contract-difftest both passed 98, failed the same
four and ignored ten. Three failures name missing location or motion
fixture packages. The fourth expects a Caltrain suggestion. The full
check exited nonzero and the row remains at rung 2.

[observed] In the first kmutate sample 27 of 86 changes survived.
Rust limit values, malformed strings, partial writes, truncated rows
and exact digest workspace bounds now distinguish 26 of them. The
remaining edit replaces true with itself. There were no timeouts.

[observed] The new 15 paired quote rounds measured 41.56 ns per call
for Rust and 109.15 ns for K. The median paired change was +162.83%
with inclusive quartiles +150.74% and +208.06%. The Rust repeat
quartiles were −0.76% and +0.24%. The host was shared during the run.
Both paths reuse a 128-byte String. K additionally uses a 128-byte
buffer and the wrapper and quote body have 48 and 112 byte frames.
The run excludes plan packing. Profile the extra validation and copy
before measuring the whole path. Keep Rust.

## Clean checkout audit

[observed] A missing type in the Rust plan panics, even with empty
input. A missing schema row previously looked like a short workspace,
so the adapter could keep retrying. K now signals invalid plan rows
separately. The adapter panics only on that signal in the read path.
Observed inputs over the byte budget stop before type lookup or the
examined callback. Three additional tests covered both precedence
orders and the schema case on stock Rust and the adapter. Both passed
all three. The bridge checks sizes before building the u32 columns.
The infallible Rust quote and encode signatures still require a panic
on an unrepresentable output. These tests do not establish behavior
for arbitrary corrupt Plans. Projecting malformed string references
can still fail in the Plan accessor.

[observed] All 39 files in archive 8389c110f retained the same hashes.
Both targets built without RUST_TREE. On macOS arm64, all 128 tests
passed under optimized native, forced checks with sanitizers, Pilot
and wasm32. Lean approved 886 sites and retained 629 checks on each
target. The trace entered 13 of 13 local K functions. Seven targeted
edits failed. The new kmutate sample initially accepted 10 of 86
changes. Boundary vectors and tests for invalid references and
workspace precedence left only the identical true token. The current
TSVs describe this new sample. All three crate tests passed. The
dependent again passed 98, failed four and ignored ten. Stock Rust
failed the same tests. The gate exited nonzero. Linux was unavailable.

[observed] The 15 paired quote rounds measured 41.56 ns per call
for Rust and 115.11 ns for K. The paired median change was +168.21%
with inclusive quartiles +139.97% and +206.88%. Rust repeat quartiles
were −2.31% and +1.85%, with larger outliers on this shared host.
The reusable 128-byte output, extra 128-byte K staging and 48 and
112 byte stack frames were unchanged. This remains a regression.
Retain Rust pending profiling and integrated comparisons.

## Independent audit rerun on 2f0700f0

[observed] The refreshed base required fields, radix and pull. Its
digest used a different indentation style. Normalizing whitespace in
the generated join kept the vendored bytes intact. The limit on
published rows can mask a broken visit guard. A direct threshold test
and actual large lists cover both decisions. The 130 vectors and
private tests passed 139 cases on each backend. All 14 local functions
were reached. Lean approved 1,047 sites with 704 residual on each
target. See AUDIT-RESPONSE.md for the dependent failures.

[observed] Fifteen paired quote rounds gave medians of 48.60 ns in
Rust and 129.00 ns in K. The median paired change was +161.21% with
inclusive quartiles +144.43% and +195.92%. Rust repeat quartiles
were −7.64% and +5.53%. The 128-byte output, 128-byte K staging and
48 and 112 byte wrapper and quote frames remain. The sample measures
the quoted string only. Keep Rust while the regression and integrated
cost remain open. No syntax change is needed for the guard helper.

## Second independent audit on 9d7587d8

[observed] One-field records exposed the zero-child fast path. An
enum comparison must check the complete decoded length before it
compares the bytes. A private cursor check also distinguishes an
invalid first digit from a later parse error. The new tests exercise
all 14 local functions. The two Lean targets each approved 1,043
sites with 708 residual. All 152 tests passed on each backend. The
four dependent failures also reproduced in stock Rust. No new
language feature was required.

[observed] Across 15 paired rounds of 50,000 quotes each the median
Rust time was 41.41 ns and K took 113.45 ns per call. The paired
increase was 171.42% with inclusive quartiles 98.88% and 175.97%.
Rust repeat quartiles were −2.15% and +10.06%. Both sides use a
128-byte result buffer. K adds 128 bytes of staging and the native
wrapper and quote frames are 48 and 112 bytes. This isolated quote
path regressed. Keep Rust and measure copying and full schema and
codec costs in the integrated profiling pass.

## Integration tip 03cc7428 on compiler 3214567e

[observed] The num port changed after it was vendored. `vendor/num/utf8.lsrk`
now calls `base_validate` from base text, which the join already holds,
and `vendor/num/records.lsrk` adds `NumSegment`. Both are copied unchanged.
All seven base files equal snapshot 007 byte for byte. The full check passed
152 of 152 tests on each of the three arms and on wasm32. Lean approved 1,044
sites with 706 residual on each target, one residual fewer than on 9d7587d8.
Eleven seeds each failed at least one test. Seven generated groups compared
their counts, three of them a million calls each.

[observed] Per-entry K controls (review item 1, `./check.sh entries`). With
every K result corrupted under one adapter entry at a time, all six public
entries (`quote_json`, `encode`, `decode_string`, `decode`,
`decode_observed`, `state_schema`) failed the generated comparison. The three
helpers in `wire.rs` (`width`, `Columns::read`, `pack`) make no K call. They
project the plan and value into words for K. None passed with K corrupted.
See `oracle/entries.tsv`.

[observed] The dependent gate is unchanged. contract-difftest passed 98,
failed 4 and ignored 10, through the adapter and in the unmodified reference,
and the four failures match by name and assertion. Following review item 7,
the check now passes on that parity and records `rung3_status` as open
rather than exiting nonzero. Rung 3 is not claimed. Keep Rust.

[observed] The vendored num files changed, so all three K files were swept
again (review item 6): quote 6 of 6, codec 40 of 40 and schema 39 of 40
refused. The schema survivor is kmutate's identical `true` → `true`
replacement, already documented. `oracle/kmutate-provenance.tsv` gives the
hashes of each swept file, the other K files, the tests and vectors, the
vendored files, the check scripts and the compiler.
