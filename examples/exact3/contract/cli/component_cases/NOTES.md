# Component fixture handoff

## For the lead

No shared layout changes. Stage shared.lsrk, shared/compile_call.lsrk
and shared/diagnostics.lsrk unchanged beside the group join.
The group order is dispatch, alias, growth, parity, lifetime, then
generated replay functions. Hoist named imports. The locations cost
comparison builds separately with the sibling's own cost implementation.
Avoid linking two copies of its exports. The consumer in this directory
claims no source rows.

Replace the local text callback schedule with the driver's
cli_compile_at_tier when available. The adapter uses 0 for compile,
1 for compile_inline, and 2, 3 and 4 for explicit Inline, Defs and
Frames. Only the ordinary operation needs stage 17. The original Rust
driver also distinguishes compile_inline from the explicit Inline tier.

The supplied-file, mapped and verification paths still need driver,
graph and locations producers. The paired lowerings need syntax,
types, analysis and contract-lower, including shared versus inline
admission. The test support layer also needs CoreEngine, plan encoding,
link admission and kernel snapshots. Keep generated style candidates
and original test assertions in the Rust oracle.

The lane brief counts physical lines. Its 4,017 lines omit seven
terminal empty segments counted by the plan. The paths match GROUPS.tsv.
