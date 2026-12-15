# Forma conversion lane

**Blocked at rung 2. Keep shipping Rust.** Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and Laser
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. The latest integration
merge is b6a8643bd. No reference-tree or compiler changes.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 2 | 1,431 | Icons and motion untouched |
| 1 | 0 | 0 | |
| 2 | 6 | 2,399 | Four partial source files (2,095) and two replayed tests (304) |
| 3 or 4 | 0 | 0 | |
| Total | 8 | 3,830 | Counts are whole Rust rows, including retained code |

## Changes

Only tests/it/forma_gen.rs rose, from rung 0 to replayed at rung 2.
Both missing Plan inputs now run through the sibling K TypeScript
emitter, including export filtering. All 10 generation cases and the
separate 9-line golden now have K replay. The compiler producing the
Plans is still Rust.

| Partial source | K now owns | First unavailable entry |
|---|---|---|
| forma_gen.rs (622) | Export visibility, standalone colour selection and compaction before the five writers and admission | cli_params_of |
| forma_import_css.rs (582) | Raw CSS reading, ordered declarations, winner table, ranking and refusals | cli_compile_session_check_path_source_with_overlays |
| forma_import.rs (542) | Source pair ordering, default names, directory actions and count encoding | forma_import_dtcg_import_with |
| forma_export.rs (349) | Baseline replacement requests, temporary paths and pinned evictions | forma_export_dtcg |

Icons (1,125 lines) need cli_compile_path and layout. Motion (306)
needs cli_motion_sites. Neither fixture calls this conversion path.
The six probes and retained Rust line counts are in BLOCKERS.md and
repro/. LSR1005 and LSR0107 cost workarounds and block zero rows.
Rust still supplies resolution, non-colour values, request decoding,
importers, DTCG, overlay retries, command dispatch and filesystem calls.
The lead needs to supply the producer and effect interfaces in NOTES.md
before full integration. No review was requested under the lane's
prohibition. The Astra 6.3, Fable and Neon seats remain open.

## Checks

The full pre-change check failed in both Cargo suites. At the current
pin it passed 500 local tests, 578 Wasm comparisons and five captures.
The updated conversion replay passed 745/745 under Native O3, sanitizer
and Pilot. The two Plan cases passed 2/2 and both failed on bypass.
Wasm compared 818 answers. Native and Wasm Lean counts per target
were 1,497 approved and 921 residual for conversion, 1,532 approved
and 850 residual for the sibling emitter. See research.md for the
limits of the 2,224,128 Unicode comparisons and the twelve groups of
one million generated inputs. Muting the 33 entries failed 589 cases.

The paired median K/Rust ratios were 1.360 for camel case, 1.547 for
screaming snake case and 3.776 for CSS cascade. The CSS binding also
borrows 28(N+1) bytes per N-byte input. See research.md for intervals,
output capacities, limitations and proposed measurements. No parity
or integrated speed claim.

Two private guard tests passed and refused both seeded regressions.
The previous nine targeted mutations were refused as well. The new
seed-1 sample refused 15/18 initially. Two misses now have regressions
and one is equivalent under the documented bound. See
mutation-survivors.tsv and research.md.

| Cargo run | Passed | Failed | Ignored | Dependent passed | Exit |
|---|---:|---:|---:|---:|---:|
| Stock | 1,813 | 82 | 1 | 19/19 | 101 |
| Adapted | 1,814 | 81 | 1 | 19/19 | 101 |

Both runs passed 10 generation, four export, one import and 10 Forma CLI
cases. The original compiler passed 10/10 motion and 23/24 icon cases.
The grouped icon mismatch reproduces in isolation. Both runs failed
it, llp1248_wave1, pages, ported and vnext. Both it runners overflowed
their stacks and aborted, leaving unreported cases unknown. Only stock
failed compile_cost. The adapted run added no observed failure. See
evidence.json and oracle/*-failures.txt and oracle/*-icon.txt.

All six Rust captures matched committed data. Each of the 23 direct
K bindings in the adapted modules has a control assertion. All passed
normally and all failed on selective bypass. The driver checks the
names and Cargo totals. Its first parser missed four named failures
because usage output split the test result over two lines.

The post-change evidence combines the updated local, private guard,
capture, routing and adapted runs with the unmodified stock suite from
the pre-change check at the same pins. The driver still returns failure
when either Cargo suite fails. No failed target is waived.

## Repository gate

npm run check exited 1. It printed "All budgets within cap. 7 categories
inspected." The cap tests and issues each reported a node ETIMEDOUT,
and LLP references reported "spawnSync python3 ETIMEDOUT". The gate
reported "4 check(s) failed in 60.05s." The separate runs passed
22/22 cap tests and issue format. The standalone ref-check passed 328
LLP documents and 2,173 references with zero errors and zero unchecked.
The combined gate remains failed.
