# Contract lower parameters

The five assigned Rust files total 3,721 physical lines. Each has a
partial K replacement. No complete source or standalone test file
is claimed. The lead's newline-split count is 3,726. See coverage.csv
for the five source rows and README.md for the interface and ownership.

## Checks

* The production module builds with the pinned compiler and Lean.
  Of 1,777 sites 1,072 were certified. The 705 residual checks remain.
* All 534 reference vectors agree across 84 tests on native optimized,
  ASan/UBSan and Pilot. All 84 pass in Wasm. Its joined test module has
  1,753 certified and 788 residual sites. The 37 behavior mutations
  failed the tests. The separate kmutate sample rejected 51 of 52
  changes. See mutation-survivors.tsv for the redundant private guard.
* The generated ABI adapter ran 205 contract-lower tests successfully
  with 3 ignored and all 25 exact-core-eval tests successfully. Traces
  show 27 lower entry points across the five files. The evaluator
  reached component identities, token construction and fallback warnings.
* The unchanged lead aggregation failed on 13 locations outside params.
  In scratch, including the ten dependency files listed in NOTES.md
  produced a verified 76-file static library. The shared files are unchanged.
* The optimized naming benchmark has nine pairs. Median times per
  20,000 calls were 4.147 ms Rust and 4.540 ms K. Peak process RSS
  was 2,128 KiB for the two arms together. See baseline.txt.

## Remaining work by file

* params.rs needs the checked Forma design, package merge, token layout
  and fold probes, plus materialization of diagnostic maps and spans.
* params/rewrite.rs needs the syntax and component visitor, ownership
  graph, scope policy and publication of the rewritten tree.
* motion.rs needs the merged fold and mutable expression, argument,
  keyframe and style visits that create and publish motion sites.
* var_tokens.rs needs checked row kinds and roles, syntax traversal,
  carried spans, file caching and final row deletion and diagnostics.
* scale.rs needs the kernel expression and shadow codecs, column
  refusal checks and the declaration list in the lowering context.

See the lane BLOCKERS.md for producer paths and the quotient and editable
parameter examples. The readiness claims apply to synchronous projections.
Rust owns the full lowering job and unported operations. The separate
integration and reference failures below remain open.

## Failures and recovery

* The first link reported E0463 for contract_lower, then the Apple
  linker reported "Not an int attribute". Adding Cargo dependency
  directories and matching workspace thin LTO fixed the standalone link.
  The locked dependency fetch and earlier scanner results are recorded
  in research.md.
* The first CLI scrub check used 145.63825 ms of the allowed 100 ms.
  Restricting trace I/O to once per site and process fixed that check.
  The initial unindexed adapter failed the 1,500-line design time budget
  and the 5,000-line case did not finish before an abort. A gallery path
  check failed under a temporary directory containing target. The K
  resolver now builds an index and fixtures use the control's directory.
* The first entry and expansion build reported "Lean cutpoint check
  failed. Function not proved." Local loop bounds now verify. Two
  intermediate mutations picked up an unresolved K function, and the
  new resolver initially failed the Rust missing documentation lint.
  The final build uses a frozen replay template and documented methods.
  More intermediate output and the exact minimal example are in
  research.md and the lane BLOCKERS.md.
* The Notes instruction check failed at 34,174,854 and 34,341,581 in
  earlier attempts. The latest adapter measured 34,220,438 versus
  33,864,402 for the pinned Rust control. Both exceed 33,762,858.
