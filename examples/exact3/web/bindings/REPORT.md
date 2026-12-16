# Static web bindings · Update 7

**Keep shipping Rust.** Neither requested row advanced. The larger
row, binding-stops.rs, now uses the base JSON reader in K. The
binding-members.rs path now uses the active group's walk. Both still
need operations that those providers do not expose. The [coverage
table](coverage.csv) covers all 3,633 assigned lines.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 1 | 289 | Historical publication hashes missing |
| 1 | 0 | 0 | |
| 2 | 9 | 3,344 | One complete source, five partial sources, three replayed test files |
| 3 | 0 | 0 | No passing integrated comparison |

The provider snapshot is 03cc742837. The tests use compiler 3214567e,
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

The inventory first failed with `ValueError: vendor/base/006/fields.lsrk must equal snapshot 007`. All 18
vendored files matched 007 byte for byte. The strict arithmetic check
then caught a [NaN payload mismatch](oracle/nan-failure.txt) at input
5,570. The local K evaluator now quiets NaNs while preserving their
payloads on the pinned host. The additional 405 pairs passed.

* Lean verified native64 and Wasm32 with 4,089 approved sites and
  2,274 retained checks on each. The [replay](replay.json) passed
  1,568 tests in optimized native, ASan/UBSan and Pilot, including 244
  byte results and 3,846 query rows. Production Wasm passed 6,574 calls.
  The [boundary suite](limits.json) passed 26 tests in the same three
  modes and 6,598 Wasm calls including the production cases.
* The native comparison passed 27 million generated inputs, including
  a million each for symbol lookup, membership policy and reached slots.
  The [proof comparison](proof-bits.json) checked a million inputs for
  each of two entries. [Frame resolution](frames.json) passed 296 pairs.
* Only symbols.lsrk and observe.lsrk received new mutation sweeps for
  the two transfers. The [audit](AUDIT-RESPONSE.md) accounts for 840
  initial edits across 21 files. Of 67 distinct survivor positions,
  54 were caught on recheck and 13 have [equivalence arguments](mutation-survivors.tsv).
  The separate writer timeout remains unresolved.
* The check rejected 40 export bypasses, 14 audit faults and 53
  additional mutations. The [42-group join](combined.json) passed
  on both targets. The joined Wasm also passed the 6,574 bindings
  calls, 189 embed calls and the scope and window probes.

## Timing and adoption

[Eight paired trials](research.md) record raw samples, memory,
Rust controls and uncertainty. All used production K hash ea3e7810f6a6.
The median K/Rust ratios were 0.779 for rollback, 1.531 for DOM,
1.162 for versions, 0.596 for membership frames, 1.644 for constants
and 1.563 for reached slots including plan conversion. Each central
range crossed parity. None establishes parity.

K took 1.968 times as long for one symbol lookup per compiler response
and 26.009 times as long for 16 repeated lookups. K decodes the same
JSON for every writer. Rust retains a map. Profile batching or indexing
edges per overlay generation and measure integrated publication before
considering adoption. The lane excludes reviewers, so the design panel
seats remain open.

## Repository checks

The repository gate exceeded its budget on repeated runs. One ended
with `LLP references and metadata: spawnSync python3 ETIMEDOUT` after
60 seconds. Individual commands passed seven budget categories, 22
caps tests and issue validation. The standalone reference scan passed
2,305 references in 337 LLP documents with zero errors and zero
unchecked entries.

## Linked tests and controls

The [full check](evidence.json) exited 1 after about 50 minutes with
`RuntimeError: Rung 3 failed. See integration.json and linked diagnostics.`

| Unmodified suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| [exact-static-web](oracle/exact-static-web.txt) | 1,038 | 46 | 250 |
| [exact-web-routes-check](oracle/exact-web-routes-check.txt) | 85 | 6 | 21 |

All 455 active web library tests passed with 117 ignored. All four
active root-height cases passed. The mechanism matrix passed 10/10.
The [isolated publication comparison](matrix-repeats.json) passed
100/100 linked and 100/100 with the original code restored.

The [control](stock.json) reran the failing cases only. The restored
[web](oracle/stock-exact-static-web.txt) and
[routes](oracle/stock-exact-web-routes-check.txt) builds reproduced
the same 52 failures at the same panic locations. All 11 web cases
that printed assertion values agreed. The diagnostics include fixture
differences and denied network operations under the offline runner.
No linked-only failure was observed. Both suites must still pass for
rung 3. The remaining source operations independently block promotion.
