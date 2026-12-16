# Fast-path admission and distribution

Run `./check.sh` in this directory for the linked tests, Lean and replay.
Use `./check.sh mutate` for the additional fault sample and
`./check.sh bench` for the [paired measurements](research.md).

| Rust in src/fast_path.rs | K implementation |
|---|---|
| FastPathExitReason | FxExit, fx_property_text |
| in_flow | fx_in_flow |
| Admission::new, item and finish | fx_admit_parent, fx_admit_item and fx_admit_finish |
| Bases::add and exit | fx_bases_add and fx_bases_exit |
| Stack::new and step | fx_stack_start, fx_stack_index and fx_stack_step |
| diagnose_fast_path_exit | fx_diagnose_start, fx_diagnose_child and fx_diagnose_fast_path_exit |

K writes the six admission words and four basis words. The caller lends
their storage and reads the result. The diagnosis also owns an unknown
flag, an extras sum and a count. An unknown base stops item sizing.
Admission still has to visit the following children and propagate length
errors. FxStack owns its reverse cursor and phase shares. Only K chooses
the target index, assigns its size and decides when to stop. In
the full solver, [fx_targets_at and fx_targets_finish](../shared/targets.lsrk)
read and publish each size on the shared line. Static names
in Rust preserve the public lifetime and must match the K bytes on return.

The diagnostic adapter borrows the API tree at the current generation.
It services K requests for raw children, display, text and style. The
vendored API cursor decides what to skip, when to expand its backing
storage and which boxes enter the diagnosis. The caller releases scratch
at return or failure. The observer can also run a stock diagnosis on the
tree and space of a successful inline answer. This covers the original
cases that would otherwise bypass admission. The group gate requires
observations from all ten fast_path_equal tests. The original assertions
run separately in the linked suites.

The adapter contains 263 Rust lines. Observation and timing add 355 Rust
lines. The local Python and replay code add 289 lines. These counts
exclude shared helpers from the core and item groups.
