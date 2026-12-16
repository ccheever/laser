# Producer group report

The 12 assigned paths account for 2,998 physical lines and 3,010 lines
by the lead's inventory convention. Rung 2 contains all 12. Rungs 0, 1,
3 and 4 contain none. Two sources are complete (114 inventory lines),
four partial (1,648) and six test files replayed (1,248).
No push and no edits to the Rust tree or shared providers.

K owns the Adding lease and issued slot check, time uniform and splice,
stable look partition, declaration and step descriptors, post and mip
selection, restart observation, token and draw checks. Host ownership
persists in four source paths.

| Path under game/render-core/src | Blocked remainder |
|---|---|
| producer.rs | External Producer dispatch, names, mutable pipeline facade and renderer resources |
| producer/registrar.rs | User pose order and pixel functions, resource vectors and external hook bodies |
| producer/sync.rs | Typed look and pose references, store update and subscription loans, Draw facade and seam callbacks |
| rows.rs | Lifetime-bound LookChange and Owner values and their groups lent to renderer/world |

See BLOCKERS.md for compiler diagnostics and NOTES.md in the producer
directory for the exact shared join additions. No change was made to
the independent values group's 237 vs 238 line discrepancy. A call
to the full manifest validator returned
`AssertionError: game/render-core/src/faults.rs`. The producer driver
validates the 12 local claims and reads the lead's GROUPS.tsv order.

## Tests

The producer verification covers 75 functions, 99 of 181 approved sites,
82 residual sites each for native64 and wasm32. All 32 test functions
passed on native O3, ASan/UBSan, Pilot and Wasm. The differential compared
1,955 vectors and 1,000,000 generated splice cases. All 39 named faults
were refused. The 317 sampled kmutate changes produced 314 refusals and
three equivalent programs recorded in mutation-survivors.tsv.
The first sweep driver stopped on the two registrar equivalences because
kmutate returns status 1 for survivors. The rerun requires the exact
equivalence ledger. The first row harness rejected the mutable record
prefix (LSR0107). The final replay supplies the complete scratch array.

The initial direct coverage check failed with
`AssertionError: ['rc_pipeline_bias', 'rc_post_multi']`.
The local driver adds both to the direct probe.
The stock run failed at every_test_file_is_registered. The exact output
was `run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }`.
The adapter showed the same failure. Bun 1.4.5 is absent, and installation
is outside scope. This prevents a clean rung 3 result.

The Laser repository gate passed all 22 cap regressions, issue validation
and reference validation. The mip comparison recorded 21 paired timings
and nine process memory triples. K took 10.42% less time at the median,
with identical median peak RSS of 1,671,168 bytes. See paired.csv, memory.csv
and research.md in the group. The integrated cost remains unknown.

## Integrated replay

The final producer `./check.sh` returned zero after comparing stock
and overlay outcomes across 38 test programs. Both Cargo runs exited
101. The 54 assigned cases all passed with K calls in their traces.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-game-render-core | 499 | 1 | 8 |
| exact-game-2d | 236 | 0 | 2 |

The additional exact-game-post cinematic case passed. The production
join verified 2,253 of 3,043 sites on each target and kept 790 checks.
Across the join, 311 early returns, 14 substituted answers and 30 direct
binding bypasses were refused. The direct and suite witnesses overlap
and cover all 324 referenced entries. Four passing host-only checks
in the traced render-core binaries are listed in evidence.json.

Next, merge the providers and probes listed in NOTES.md and reconcile
the values ledger. Run the unchanged registration check with workspace
Bun available. A full port also needs typed producer callbacks and
storage loans. Keep shipping Rust while these are unresolved.

## Update 7 per-file runs

The pre-edit rerun reproduced the preceding counts. Each subsequent
row below is cumulative. The subscription probe initially failed to
compile with `error: include macro expected single expression in source`.
Grouping its two blocks fixed the include. The corrected direct probe
and all executable controls ran against the completed subscription
build and its suite logs. The command list for that run was reconstructed
from the baseline commands with the actual binding identity.

| Source change | Functions | Approved / sites per target | Vectors | Tests per arm | Named faults | Sweep refused / tried | Bypasses / wrong answers / direct |
|---|---:|---:|---:|---:|---:|---:|---|
| sync subscriptions | 76 | 99 / 181 | 2,019 | 33 | 41 | 323 / 326 | 312 / 14 / 31 |
| producer scene pairs | 77 | 103 / 191 | 2,083 | 35 | 43 | 361 / 366 | 315 / 14 / 34 |
| registrar uploads | 79 | 103 / 192 | 2,147 | 36 | 45 | 396 / 401 | 318 / 14 / 37 |
