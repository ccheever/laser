# Processor evidence limits

K owns the median, extrema, total ordering and mean_khz for typed snapshots. The check runs the unmodified processor tests with those calculations redirected to K. A computed NaN median is compared by class. Every other result, including signed zeros, is compared by bits. Only distinct numeric calls are replayed across the three K builds.

The pinned tests also exercise cpuinfo parsing, record validation and host counters. The numeric adapter does not cover those paths. The identity-only case exercises no numeric entry. Live affinity, perf and procfs evidence needs a Linux or Android host. The original text reader and writer remain Rust controls.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

The new snapshots cover repeated frequencies, no elapsed policy time,
counter regression and release-mode sum wrapping. The column owner uses
in-place insertion sort. This favors the short block columns used by
the fixtures. Rust uses a faster general sort for long unsorted inputs.
No speedup is claimed. No K entry decodes text or raw counter records.
