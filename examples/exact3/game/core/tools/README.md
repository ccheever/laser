# Core development tools

This directory implements the Tools group of [the Core plan](../PLAN.md).
The table gives the target interface. [Coverage](coverage.csv) records the
part actually implemented. Keep development state separate from saved and
checkpointed data. The simulation owns one tools session per history.

| Rust | Laser K | State and publication |
|---|---|---|
| Section, Difference | GcSection, GcDifference | Core types. The comparison owns the capability name, ordered tags and both text spans. |
| Difference::at | gc_difference_at | Clip the two validated UTF-8 loans at a shared boundary. Publish lengths after both fit. |
| Difference::describe | gc_difference_describe | Render into a detached report using borrowed registration names. |
| first_difference, first_difference_shallow | gc_first_difference, gc_first_difference_shallow | The comparison owns two parse tables from Saves, selects the first section and requests detail only for deep comparisons. |
| Sim::first_difference, Sim::first_difference_except | gc_sim_first_difference, gc_sim_first_difference_except | Borrow retained images and page comparisons until the first eligible result. Skips belong to the caller. |
| Script, OrderDependence | GcScript, GcOrderDependence | The script lends events. A private trial owns its twin handles, cursor and first mismatch. |
| Sim::permuted, first_order_dependence | gc_sim_permuted, gc_first_order_dependence | The trial requests copies, inputs, steps and comparisons. Discard both copies on exit. |
| WarningKind, Warning, Sim::warnings | GcWarningKind, GcWarning, gc_sim_warnings | Session owns ordered sites, first sentences, counts and resource streaks. Reads return a snapshot. |
| WatchId, RowChange | GcWatchId, GcRowChange | The issuing history owns the serial, subscriptions and retained changes through unwatch. |
| Sim::watch, Sim::unwatch, Sim::watched | gc_sim_watch, gc_sim_unwatch, gc_sim_watched | Check lifetime before lookup. Track direct and fallback rows. A restore appends to existing records. |
| Marked, Waiting, Running, Awake | GcMarked, GcWaiting, GcRunning, GcAwake | A detached report owns ordered marks, input groups, waiting counts, tracks and argument count. |
| Awake::is_empty, Sim::why_awake | gc_awake_is_empty, gc_sim_why_awake | Read metadata loans from marks, queues, outbox and presentation. No world value encoding. |

Use the pinned environment and set RUST_TREE to the Exact3 reference.
Run ./check.sh for the receipt and ./check.sh bench for paired timings.
The production order is listed in join, after the Core providers.


## What runs

The manifest lists ten K files in link order. Its 1,441 lines include
450 lines of privately named Data and decimal helpers. The native
boundary uses flat GcToolsPick and GcToolsValue records plus caller
storage. See [integration notes](NOTES.md) for what still belongs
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

To repeat the sampled sweep from this directory run

    MUTATION_LIMIT=10 bash oracle/sweep.sh rows value view text diff
    bash oracle/sweep.sh clip order why warn watch

A change to the checked inputs invalidates the corresponding cache in
mutation.json. The extra selector corpus runs every time. Review
mutation-survivors.tsv for equivalent branches, including the rule
that nothing beyond the committed byte count survives a failed write.

The oracle excluding adapter and TSV data has 1,553 lines, including
614 Rust lines. The adapter and its integration checks have 753 lines,
including 555 Rust lines. These are scaffolding. Generated bindings,
copied Rust game code and fixtures are build outputs.
