# Expression group report

Five source files and the unmodified operand-limit suite reached rung 3
at the group interface. The typed expression visitor remains partial.
This covers the seven assigned paths only. The combined K crate does
not yet lower a whole application independently.

| Rung | Files | Physical Rust lines | Scope |
|---|---:|---:|---|
| 3 | 6 | 1,590 | asserts, shape_types, static_data, stmts and tagged_enums (1,449), plus operand_limits (141) |
| 2 | 1 | 1,352 | expr, with partial typed expression coverage |
| Total | 7 | 2,942 | The lead counts an additional final empty segment per path |

## Shared expression services

No row was raised. In expr.rs K now controls the exact-name function
index and declaration/body choice, scoped inference results and cleanup,
checked reference fragments and closed-body admission. The live Rust
visitor supplies syntax, lexical lookup, function expansion, branch
inference and the active Plan builder. See NOTES.md for the missing
interfaces and BLOCKERS.md for the affected line ranges.

## Verification

* A clean Git archive of `7b2a568f86` passed `./check.sh` on macOS arm64
  with compiler `3214567e`, rustc 1.100.1 and Exact3
  `fa6a2bcc`. The before and after manifests matched across
  60,633 files and links. All seven shared base modules match snapshot
  007. The earlier independent Linux run covered a preceding revision.
* All 111 tests passed on native O3, ASan/UBSan and Pilot, and
  all 111 passed on Wasm. The Rust-free run passed too.
  The seven-module release build had 2,050 Lean-certified sites and
  1,045 residual checks. The separate two-entry JSON batch reported
  104 and 7 passing cases with both entries complete.
* The public executable matched 284 records including Plan
  reference fragments. All 64 individual bypasses changed
  results or failed. The mixed executable matched 309 records and
  rejected 65 bypasses. The latter includes the direct read control.
* Cargo passed 205 ordinary contract-lower tests, 3 ignored operand
  tests run explicitly and 25 exact-core-eval tests. The static
  decoder matched 399,236 accepted and 600,764 refused inputs.
* The run rejected all 12 targeted faults and 43 of 44 sampled
  edits to visits.lsrk. The 477 of 484 results for eleven unchanged
  files are retained from `e879b9dfc` on compiler
  `335a4d45` after checking their source and vector hashes.
  See mutation-survivors.tsv for equivalent edits and AUDIT-RESPONSE.md
  for the earlier independent findings.

The first two repository checks reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` The final `npm run check` passed
in 28.77 seconds, including 22 regression cases, issue formatting and
2,288 references across 337 LLP documents with no unchecked references.

The shared inventory passed for all 186 paths. A flat join of this
group, its foundation and the three shared modules built with 2,086
of 3,121 sites certified. At integration `e8e8008207` the all-group
join stopped at `ValueError: unreviewed vendor difference` between
`controls/vendor/color/common.lsrk` and `vendor/color/common.lsrk`.
Both are outside this group. The 24 private vendored files matched
their upstream copies.

Seven alternating optimized pairs of 100,000 playSound calls gave
median times of 6.28 ms for Rust and 128.90 ms for K including packing
and ABI overhead. Median peak RSS was 2,228,224 and 2,457,600 bytes
respectively. Other jobs were active. Raw samples are in
oracle/bench-current.csv.
