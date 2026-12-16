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

The first harness has 25 lines of Rust. No integration adapter yet.
