# Contract lowering sources

All eight assigned Rust paths are ported at rung 3. This covers
1,826 physical Rust lines or 1,834 lines under the lead's accounting.
Rungs 0, 1, 2 and 4 have zero rows at their highest attained rung.
No test file belongs to this group. No outstanding blocker.

K owns the first-name maps, request and module admission, effect
rewrites, launch graph, resource operation stream, page continuation,
surface signatures, timers, sequences, tool checks and diagnostics.
The other lowering groups still supply the checked generation, types,
expression compiler, builder, origin and view extension facilities.
The test adapter supplies those actual Rust dependencies and projects
their inputs and outputs. No whole-crate completion claim.

## Results

* The standalone library verified 1,775 of 2,933 sites. The remaining
  1,158 keep runtime checks. The aggregate verified 7,914 of 13,844.
* The 735 Rust vectors and private probes passed 81 of 81 tests on
  optimized native, sanitizer, Pilot and Wasm. Eight native comparisons
  each ran 1,000,000 generated cases.
* The normal check refused 12 of 12 seeded changes. The independent
  kmutate sample refused 36 of 36 after adding boundary cases. The
  equivalent comparison found earlier is in mutation-survivors.tsv.
* The unmodified default suites passed 205 contract-lower and 177
  exact-engine-origin tests. The default commands skipped three
  and two tests respectively. All 20 files under the lower test tree
  and 42 under the dependent test tree matched the pin byte for byte
  before the supplemental target was installed. Inline tests were
  retained. The supplemental timer, page and surface cases passed.
  Post-call traces across all three targets cover the eight modules.
* The three ignored full-width operand cases passed separately.
  Both ignored origin model tests also passed, including the 200-session
  case and one replay with seed 1162. Totals including those extra
  invocations are 208 lower tests and 179 dependent tests.
* The repository budgets, issue and reference checks passed.

## Measurement and failures

The pointer microbenchmark accepted 150,000 of 250,000 in each of
nine pairs. Median Rust time was 1.39 ms and K time was 20.59 ms.
The process peak was 10,752 KiB under the Python launcher. The first
time-based measurement was 1,536 KiB. No inference about separate
allocator costs follows from these process peaks. Keep shipping Rust.

Earlier checks exposed an unmatched-brace diagnostic mismatch, a page
capacity gap, declaration and module mutation survivors, and Lean
cutpoint failures in dispatch loops. All are resolved. Compiler
messages, remaining runtime checks and evidence limits are documented
in BLOCKERS.md and research.md. See evidence.json for the pins and
commands. The lane did not edit the compiler or the reference tree.
