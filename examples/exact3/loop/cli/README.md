# exact-loop CLI

The group interface below follows [PLAN](../PLAN.md). Each invocation owns
its words and output loans until it publishes a response or releases them
on refusal. Text lives in a validated UTF-8 pool. A packed span carries
start in the upper 32 bits and length in the lower 32. OS paths stay opaque.

| Rust at the pin | K interface | Owner |
| --- | --- | --- |
| measure::measure (public) | lo_cli_step operation 2 | Measurement job owns the requested and deduplicated rows, blocking reader, five samples, budgets, write decision and publication order. |
| measure::selections (public) | lo_cli_step operation 3 | Selection job requests the catalog and budget report. |
| measure::selection_report | lo_cli_margin, lo_cli_sort | K validates and publishes the margin, then orders path indices. Units owns the catalog and report rows. |
| measure::reading | lo_cli_reading | Reading job selects prepare, build and checks, accounts CPU and elapsed time and stops on failure. |
| measure::format_drift | lo_cli_drift | K counts unique file names, checks errors and writes the suffix. |
| measure::FIELDS | lo_cli_field | Row editor orders keys and preserves decoration. |
| main::execute, USAGE | lo_cli_step operations 1 and 5 | Invocation owns option values, operation selection, callback order and refusals. |
| main::UnitCost, largest_unit_costs | lo_cli_rank | K combines attempts in invocation scratch and publishes three or fewer ranked entries. |
| main::report_landing | lo_cli_landing | Invocation owns duration arithmetic, ordering and diagnostic bytes. |
| main::main | lo_cli_finish | K selects diagnostic, stdout and exit status. Host performs I/O. |

The binary has no public Rust functions. The two test files stay in Rust.
The table specifies the intended split. [Coverage](coverage.csv) records
which parts have executable evidence. Queue and dispatch are separate
producers. The Rust adapter will call their pinned operations until they land.

## Reproduction

Run `bash check.sh` with the pinned compiler, checker, RUST_TREE,
CARGO_TARGET_DIR and LASER_CACHE_DIR. For `bash check.sh bench` the
workload is the 32-attempt confirmation case in main.rs. Compare complete
rankings, including adapter allocation, alternating optimized Rust and
K in one process. Record elapsed nanoseconds per batch and peak memory.
This is a baseline only. A real dependent is absent at the pin.
