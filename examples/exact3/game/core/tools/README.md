# Core development tools

This directory implements the Tools group of [the Core plan](../PLAN.md).
The table gives the target interface. [Coverage](coverage.csv) records the
part actually implemented. Keep development state separate from saved and
checkpointed data. The simulation owns one tools session per history.

| Rust | Laser K | State and publication |
|---|---|---|
| Section, Difference | GcSection, GcDifference, GcToolsAnswer | Core types. The comparison owns the capability name, ordered tags and both text spans. |
| Difference::at | gc_difference_at | Clip the two validated UTF-8 loans at a shared boundary. Publish lengths after both fit. |
| Difference::describe | gc_tools_description, gc_difference_describe | Render into a detached report using borrowed registration names. |
| first_difference, first_difference_shallow | gc_first_difference, gc_first_difference_shallow, gc_tools_explain | The comparison owns two parse tables from Saves, selects the first section and requests detail only for deep comparisons. |
| Sim::first_difference, Sim::first_difference_except | gc_sim_first_difference, gc_sim_first_difference_except, gc_tools_explain | Borrow retained images and page comparisons until the first eligible result. Skips belong to the caller. |
| Script, OrderDependence | GcScript, GcToolsTrial, GcOrderDependence | The script lends events. A private trial owns its twin handles, cursor and first mismatch. |
| Sim::permuted, first_order_dependence | gc_tools_twin, gc_tools_batch, gc_sim_permuted, gc_first_order_dependence | The trial requests copies, inputs, steps and comparisons. Discard both copies on exit. |
| WarningKind, Warning, Sim::warnings | GcWarningKind, GcWarning, GcToolsRead, gc_tools_issue, gc_tools_next_write, gc_sim_warnings | Session owns ordered sites, first sentences, counts and resource streaks. Reads return a snapshot. |
| WatchId, RowChange | GcWatchId, GcToolsSubscription, GcRowChange | The issuing history owns the serial, subscriptions and retained changes through unwatch. |
| Sim::watch, Sim::unwatch, Sim::watched | gc_tools_subscribe, gc_tools_unsubscribe, gc_sim_watched, gc_tools_visit, gc_tools_change | Check lifetime before lookup. Track direct and fallback rows. A restore appends to existing records. |
| Marked, Waiting, Running, Awake | GcToolsGroup, GcWaiting, GcToolsRunning, GcAwake | A detached report owns ordered marks, input groups, waiting counts, tracks and argument count. |
| Awake::is_empty, Sim::why_awake | gc_awake_is_empty, gc_tools_activity, gc_sim_why_awake | Read metadata loans from marks, queues, outbox and presentation. No world value encoding. |

Use the pinned environment and set RUST_TREE to the Exact3 reference.
Run ./check.sh for the receipt and ./check.sh bench for paired timings.
The production order is listed in join, after the Core providers.


## What runs

The manifest lists 15 K files in link order. Its 1,945 lines include
450 lines of privately named Data and decimal helpers. The native
boundary uses generated numeric records and exclusive loans of caller
storage. The five source rows remain partial at rung 3. See [integration notes](NOTES.md) for what still belongs
to the typed simulation.

With LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR set,
run ./check.sh build to build K without a Rust tree. For a full run
also set RUST_TREE to the Exact3 checkout and use the pinned toolchains.
The script works in CARGO_TARGET_DIR/tools. It regenerates vectors,
compares their bytes, runs Laser and Wasm, generates seeded inputs,
checks targeted faults, runs the original Core and Scenario suites
and exercises omission controls. The original source tree is read-only.
The last stage repeats the four selector mutations that required
additional Rust cases. Use ./check.sh bench for raw paired batches.

The K side owns save selection and detail, warning and watch tables,
activity groups, track labels and the trial cursor. The host still
provides registered operations and live simulation storage. It converts
the emitted records to public Rust values, retains original source
references, lends keyed owners and keeps a typed RowChange mirror.
See [blockers](BLOCKERS.md) for individual limits and reproducers.

The original ten mutation receipts are in mutation.json. The verifier
reconstructs that exact compilation unit from the live sources. Each
additional owner has an independent receipt in owners.json keyed to the
compiler, declaration closure, vectors, tests and result file. Run
`python3 -B oracle/extended.py verify` to validate all receipts. For an
edited owner, e.g. trial.lsrk, run
`MUTATION_LIMIT=16 bash oracle/owners.sh trial`. Use 10 for detail.
The fast pass runs just its Wasm tests. Survivors also face the native
three-arm run. Keep both jobs within the shared-machine limit.
The extra selector corpus runs every time. See mutation-survivors.tsv
for equivalent edits.

The oracle excluding adapter and TSV data has 2,246 lines, including
770 Rust lines. The adapter and its integration checks have 1,353 lines,
including 1,107 Rust lines, plus a 24-line binding manifest. These
are scaffolding. Generated bindings and copied game code are build
outputs. The deliberately rejected files in repro/ stay outside join.
