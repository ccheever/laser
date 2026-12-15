# Static web modes lane

Seven assigned files cover 3,934 Rust lines. Rung 2 has window_mode.rs
complete (252 lines) and mode.rs partial (498). Rung 0 has all five
Rust test files (3,184). No files are at rung 1 or rung 3. The seven
reference files are unchanged.

The production group has 1,055 K lines. Both release targets built with
Lean, each with 1,000 approved sites and 646 residual checks. All 714
cases passed on optimized native, ASan/UBSan and Pilot, with 1,154
wasm calls and three million generated native comparisons. The mutation
sample refused 361 of 372 faults. Eleven survivors have documented
invariants. Two more script faults were refused. The nine-pair timing
and memory baseline is in baseline.json.

The final pin rerun and stock Rust each passed 10 and failed 31, with
the same cases failing. Both passed both census tests. Among 233 files,
232 matched exactly. Only one random temp directory name differed.
The full package run passed 1,033, failed 51 and ignored 250. The
dependent rerun passed 85, failed 6 and ignored 21. The earlier run
passed 83 and failed 8. These broader runs predate the final admission
changes. Evidence combines fresh differential results with retained
Cargo logs and per-file mutation runs. The report command exits nonzero.

## Blockers

* The pin matrix uses retired syntax and incompatible publication
  expectations. Only 18 of 41 tests reached observed entries. The first
  census case goes directly to sibling APIs. No complete Rust test file
  replay is claimed.
* The sibling finite visitor uses a Rust callback. The Rust adapter
  supplies finite templates, style bridge calls, generic Debug errors
  and container conversion. Error ordering across multiple failing
  expressions remains unproved.
* The web and dependent suites have stale artifact records, missing JS
  tools, socket denials and other failed assertions. See oracle/failures.
  An intermittent extra pin failure on earlier runs is unresolved.
* The lead join stops in sanitize on CtUrlRefusal. With sanitize
  omitted, WebEditsShift uses incompatible indentation. Modes joins
  with facts and embed. See NOTES.md for the lead.

Next integration requires the sibling expression and bridge interfaces,
a passing upstream oracle, and the shared web join repairs. No upstream
expectations, compiler files or shared web declarations were changed.

The repository check passed. Its reference scan checked 1,891 references
in 39,705 files with zero errors. The lead assembly of embed, facts
and modes passed laser check with zero diagnostics. All seven line
counts match the pinned Rust files.
