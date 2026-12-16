# Static web bindings · Update 7

**Keep shipping Rust.** The [second audit response](AUDIT-RESPONSE.md)
covers target-specific NaN propagation, the four missed mutations and
bounded buffer growth. The local arm64 comparison passed. Native
Linux x86-64 verification remains open. The [coverage table](coverage.csv)
still covers all 3,633 lines, with no promotion.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 1 | 289 | Historical publication hashes missing |
| 1 | 0 | 0 | |
| 2 | 9 | 3,344 | One complete source, five partial sources, three replayed test files |
| 3 | 0 | 0 | No passing integrated comparison |

The full check started at aa4e82d684. The merge to 9103dc16d5
left the assembled group code unchanged. The tests use compiler 3214567e,
Exact3 fa6a2bcc and rustc 1.100.1. The original Rust checkout stays
unchanged. The [provider requests](NOTES.md) and [reproducers](BLOCKERS.md)
specify the missing operations and affected ranges.

## Transfers and remaining blockers

* **Stops, 361 lines.** K decodes the ordered definitions and references,
  preserves duplicate-field refusals and finds the final function edge
  for a source location. Rust still opens the overlaid compile session,
  parses assignments and bodies, maps source points and applies captured
  callbacks. The missing operation is cli_compile_session_symbol_edges.
* **Members, 329 lines.** K builds resource ranges and handler inputs,
  closes slot reads and writes through initializers, excludes the router
  and chooses whole-view and partitioned reads. Rust projects visible
  plan facts, constructs scopes, decides lazy windows and walks the tree.
  The missing lexical operation is web_expr_at_arm.
* **Bindings.** Dependency discovery and retained-view publication still
  need web_derives_publish with scoped first-use effects.
* **Row elision.** The normalized row uses WebRowPlanDeps. The scope
  and census caller still needs web_expr_values with per-value spans.
* **Styles.** WebStyleParts carries the K decision. Rust still supplies
  finite leaves and publishes ordered census effects. The missing
  operation is web_expr_finite.
* **Root height.** The ignored historical comparison needs an independent
  EXACT_ROOT_HEIGHT_MAIN digest manifest. The four active cases cannot
  establish the ignored case. The whole file stays at rung 0.

## Correctness and ownership

* [The old release](oracle/target-before.txt) failed 19 x86-64
  expectations, including both reported cases. The adapter now passes
  the target to K. The comparison still requires identical wire bytes.
  K passed all 78 [target vectors](oracle/target-pairs.json). Optimized
  Rust matched the 39 arm64 cases. The x86-64 Linux probe cross-compiled
  and the adapter type-checked. This arm64 Mac lacks a Linux x86-64
  runtime. The lane prohibits installs and remote execution.
* Both Lean targets passed with 4,089 approved and 2,274 retained
  checks each. The [replay](replay.json) passed 1,645 tests in optimized
  native, ASan/UBSan and Pilot. It used 244 byte results, 3,845 general
  query rows and 78 target rows. Production Wasm passed 6,728 calls.
  The [separate boundary run](limits.json) passed 26 tests in the same
  three modes and 6,752 overlapping Wasm calls.
* The arm64 comparison passed 27 million inputs, 405 ordered arithmetic
  pairs, an additional million stack programs and 77 edge cases.
  [Proof bits](proof-bits.json) passed a million inputs on each of
  two entries. [Frame resolution](frames.json) passed 296 pairs.
* All 40 Wasm bypasses and 40 native result substitutions were detected.
  The check refused 14 first-round faults, 12 second-round faults and
  53 additional edits. N3, N6, N10 and N12 now fail both replay stages.
  The first constants sweep found two more gaps. The [new sweep](oracle/audits/constants.tsv)
  caught all 40 edits after adding opcode and memo tests. The retained
  earlier sweeps still have one writer timeout and 11 [equivalent
  edits](mutation-survivors.tsv) after recheck.
* The [42-group assembly](combined.json) failed on nine inconsistent
  route declarations and a duplicate web_split_stack. The 14-group
  dependency build plus shared passed on both targets. Its Wasm passed
  6,728 bindings calls, 189 embed calls and the scope and window probes.

## Timing and adoption

[Eight paired trials](research.md) record raw samples, memory, Rust
controls and uncertainty for production K hash c0a832f4265e. Median
K/Rust time ratios were 0.970 for rollback, 1.901 for DOM, 1.456 for
versions, 1.576 for membership frames, 2.392 for constants, 1.004 for
reached slots, 1.863 for single symbol reads and 17.144 for repeated
reads. K rescans a compiler reply for each lookup. Rust retains an
index. Profile projection, scratch costs and per-overlay indexing in a
separate pass. Parity is unproven and integrated publication cost
remains unmeasured. The brief prohibits reviewers, so all design panel
seats remain open.

## Linked tests and repository checks

The [full check](evidence.json) exited 0 on arm64 with
`comparison = matched_stock` and `complete = false`. The
[unmodified suites](integration.json) still exited 101. The separate
combined check exited 1 on the ten declarations above.

| Linked suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| [exact-static-web](oracle/exact-static-web.txt) | 1,038 | 46 | 250 |
| [exact-web-routes-check](oracle/exact-web-routes-check.txt) | 85 | 6 | 21 |

All 455 active web library tests, 10 mechanism-matrix cases and four
active root-height cases passed. The [isolated publication comparison](matrix-repeats.json)
passed 100/100 linked and 100/100 on restored Rust. The
[web](oracle/stock-exact-static-web.txt) and
[routes](oracle/stock-exact-web-routes-check.txt) controls reran the
failing cases only. The same 52 failed at the same panic locations.
All 11 printed assertion comparisons matched. No linked-only failure
was observed. The diagnostics include fixture differences and denied
network operations under the offline runner.

The repository gate timed out, including
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` The commands passed separately
on the merged checkout. They checked seven budget categories, 22 caps
tests, issue formatting and 2,475 references across 337 LLP documents
with zero errors or unchecked entries.

For the next comparison, run on Linux x86-64. Keep the strict bits
and stock controls. Resolve the provider operations, the route and
split conflicts and the historical fixture before reassessing coverage.
