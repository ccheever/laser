# Producer group report

The 12 assigned paths account for 2,998 physical lines and 3,010 lines
by the lead's inventory convention. Rung 2 contains all 12. Rungs 0, 1,
3 and 4 contain none. Two sources are complete (114 inventory lines),
four partial (1,648) and six test files replayed (1,248).
No push and no edits to the Rust tree or shared providers.

K owns the Adding lease and issued slot check, time uniform and splice,
stable look partition, declaration and step descriptors, post and mip
selection, restart observation, token and draw checks, subscription
state, sorted scene pairs, image and pixel declarations and the flat
route log. K now issues geometry ids, stores element counts, resolves
leases and computes reference totals. The pass tags stay in K until
dispatch and RcWriter charges uniform uploads. Four paths remain partial.

| Path under game/render-core/src | Blocked remainder |
|---|---|
| producer.rs | External Producer dispatch, names, mutable pipeline facade and renderer resources |
| producer/registrar.rs | User pose order and uniform writers, borrowed buffers and measured reach cache |
| producer/sync.rs | Typed look and pose references, mutable store loans and the public Draw fields |
| rows.rs | Lifetime-bound LookChange and Owner values and their groups lent to renderer/world |

See BLOCKERS.md for compiler diagnostics and NOTES.md in the producer
directory for the exact shared join additions. No change was made to
the independent values group's 237 vs 238 line discrepancy. A call
to the full manifest validator returned
`AssertionError: game/render-core/src/faults.rs`. The producer driver
validates the 12 local claims and reads the lead's GROUPS.tsv order.

## Tests

The producer verification covers 87 functions, 119 of 218 approved sites,
99 residual sites each for native64 and wasm32. All 40 test functions
passed on native O3, ASan/UBSan, Pilot and Wasm. The differential compared
2,276 vectors, 4,096 phase and bias inputs and 1,000,000 generated
splice cases. All 50 named faults
were refused. The 452 sampled kmutate changes produced 447 refusals.
Five equivalent results are recorded in mutation-survivors.tsv. One
scene-search edit can spend extra steps on a miss.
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
and nine process memory triples. The rerun measured 26.37% less time for K
at the paired median and equal median peak RSS of 1,687,552 bytes.
See paired-update7.csv, memory-update7.csv and research.md. The earlier
run measured 10.42% less time, so the size of the effect varies. The integrated cost remains unknown.

## Integrated replay

The final producer `./check.sh` returned zero after comparing stock
and overlay outcomes across 38 test programs. Both Cargo runs exited
101. The 54 assigned cases all passed with K calls in their traces.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-game-render-core | 499 | 1 | 8 |
| exact-game-2d | 236 | 0 | 2 |

The additional exact-game-post cinematic case passed. The production
join verified 2,328 of 3,145 sites on each target and kept 817 checks.
Across the join, 337 early returns, 14 substituted answers and 53 direct
binding bypasses were refused. All 24 producer substitutions failed in the
direct probe. The original tests also rejected 23 of these substitutions. The direct and suite witnesses overlap
and cover all 350 referenced entries. Four passing host-only checks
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
| rows flat buffer | 81 | 104 / 195 | 2,180 | 38 | 47 | 426 / 431 | 321 / 14 / 40 |

The full rerun included all four changes and the direct probes. It
recorded the ten additional result substitutions in the direct section.
The first rows integration stopped at `AttributeError: module 'audit'
has no attribute 'FAULTS'`. Renaming the producer module removed the
collision with the parent oracle. The final check tested 53 binding
names in 71 caller and entry combinations by source review. These
checks do not replace the executable controls.

All four affected source files remain partial. The file-specific
reproducers and blocked physical line counts are in BLOCKERS.md.
The other two sources remain complete and all six test files replayed.
The full checks reused a Cargo dependency target after the baseline.
Each join had a fresh overlay, rebuilt local crates and its own binding.

## Shared contract follow-up

No row changed status. The two complete sources remain adding.rs
and time.rs. The outstanding interfaces for the four partial sources
are in NOTES.md. The lead's assets cache also needs bounded insertion
work and the test counters described in BLOCKERS.md.

The sync and geometry additions covered 64 and 32 new Rust inputs
respectively. The first geometry sweep missed five initial fields.
Checking them before issuance rejected all seven sampled changes.
The replay's changed final newline also triggered a redundant sweep
of unchanged variants.lsrk. Its outcomes matched the earlier run.

The source checks cover 58 binding names in 76 caller combinations.
A scratch check refused 152 altered callers. These checks are distinct
from compiling a Rust fallback for each entry. The direct program
covers rc_adding_capabilities against the Rust vectors. The traced
renderer programs have no positive call to that entry. The remaining
23 producer controls are pinned in oracle/suite-replacements.tsv.
