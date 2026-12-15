# Apple tool ordering handoff

The four assigned paths cover 806 pinned Rust lines. Coverage is by
highest evidenced rung for the behavior named in coverage.csv.

| Rung | Files | Lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 806 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The source row is complete at the host request boundary (402 lines).
K owns parsing, span selection, the live address index, diagnostics,
private staging, retries, cleanup and argument frames. Rust drives
the calls, projects public Rust values and executes file, environment
and process ticket requests. Three Rust test files (404 lines) are
replayed. There are no unfinished rows or shipping changes.

## What moved

The 191-line launch_link_tests.rs moved from partial to replayed.
K now reads manifest and schema bytes. It owns launch decisions and
the refusal before source compilation, ordered world keys and values,
scheme derivation and deduplication, plist options and rendering,
multi-window checks and the Swift declarations these four cases observe.
The Rust oracle provides the unchanged private methods, compiled plan
inputs and filesystem access. This is test coverage only. The production
Swift emitter and app build pipeline remain with their owners.

## Checks on 335a4d45

* The full pre-change run passed 86 ordering and 40 fixture tests
  on each of optimized native, ASan/UBSan, Pilot and Wasm. The wider
  library check failed as described below.
* After the changes, 86 ordering and 142 fixture tests passed on each
  target, including 126 launch vectors. Standalone build passed with
  both live dependency graph cases omitted. Lean approved 317 of 455
  native ordering sites and 1,110 of 1,811 launch harness sites.
* One million order parses and one million link maps agreed with Rust.
  The new tests matched a million JSON inputs, including 50,553 refused
  inputs, and a million scene comparisons. The 15 ordering and three
  launch bypasses and all 29 named fixture mutations were detected.
  Of 72 sampled K edits, 69 were rejected. Three equivalent edits are
  explained in mutation-survivors.tsv.
* All 12 assigned Cargo tests passed before and after the change.
  Four inline tests call the ordering adapter. The other eight use Rust
  and have separate K replays. The exact-macos dependent passed 128
  with 77 ignored. Four original and four adapter standalone tests passed.
* Post-change checks ran in stages. The checker retains the pre-change
  library, dependent and stock-control results. The production archive,
  bindings and test inputs were checked against the unchanged sources.
  The new launch archive, generated tests, committed vectors, mutation
  sweeps and standalone build ran again. See evidence.json.

## Blockers and remaining work

The library reported 423 passed, one failed, 43 ignored and one
filtered. Stock Rust reproduced the failure in an exact-case run.
Both Cargo commands exited 101. The checker preserves the failure
and exits nonzero.

    ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
    Swift has 23066 lines, ceiling 23000; reduce its source

The library test at lib_tests.rs line 123 targets PID 1 with SIGTERM.
The process fence required excluding it. Other groups' external suites
were outside this run. Rung 3 remains open. The lane forbids reviewers,
so the Astra 6.3, Fable and Neon seats remain open. No compiler
capability holds back any assigned file. No shared type changes
requested. See the lane BLOCKERS.md for the process-level atomic
ticket and other friction.

The prior npm run check exceeded its 60-second budget. The separate
component results and timeout output are in research.md.

Keep optimized Rust. The updated eleven paired batches gave median
K/Rust ratios of 3.91 for parse, 2.82 for map and 3.15 combined
(95% interval 2.94–3.22). Combined peak process RSS medians were
2,883,584 bytes for K and 2,818,048 for Rust. No full Swift-link timing.
