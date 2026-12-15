# Integration notes

## For the lead

No change requested to shared.lsrk. The exported functions here are
scalar queries and synchronous writers over borrowed evaluator and syntax
data. They can run independently. The whole-plan passes in PLAN.md still
need their checked-file and plan producers. Treat cli_eval_scenarios as
one turn admission, cli_eval_asserts as one evaluated operand pair and
cli_eval_route_pages as one path completion. None accepts a CliStoreRow
root yet. No shared kind number has been added or repurposed.

Stage the shared schema once, then use the dependency list in
[oracle/join.py](oracle/join.py). It selects private declarations from
unchanged vendored files, normalizes indentation and lifts imports.
The local order is segment, location store and URL, route_pages, num,
core_eval declarations, vnext, assert_scenarios, previews, why, snapshots,
page_errors. Stage base 006 files as siblings. In an aggregate join use
one copy of each dependency declaration and keep the shared CeWriter
helpers in the same module. All group-owned definitions use cli_, CLI_
or test_cli_. Base, location, number and evaluator symbols retain their
upstream names. The group checks build independently of the Rust tree
until the differential harvest.

The adapter uses the lead's scratch-copy helper and compiler wrapper.
It bypasses only the bodies listed in the [README](README.md). Do not
count this as a full replacement for any of the three source modules.
The ten tests in static_data_pages.rs include syntax-only work and
other driver paths outside this group. Their green native results do
not establish full K replay.

## Borrow and publication rules

A new page pass calls cli_page_begin once and keeps the same word store
across literal routes, redirects and evaluated segments in that order.
Grow on 18 and resubmit the same element. Slot actions retain both the
old and pending payloads until the final resume. A failed operation
does not publish the pending roots. A writer's result is usable only on
nonnegative length. A trap invalidates the attempt. The caller releases
the borrowed inputs after synchronous completion and clears scratch
before reusing it for an unrelated pass.
