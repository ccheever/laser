# S6 image instantiations

<!-- @ref LLP 0002.003#4-sequence-gates-and-cost — remove front-end trust only for the bound fragment. -->

[observed] `S6Final/Headlines.lean` applies `S6.source_refines` to the own
unconditional image headlines for S3, homes, recipe, V2-lite, V2 and inline.
`S6Final/Axioms.lean` pins all seven statements, audits the exact empty
admission set and standard three axioms, rejects reachable project execution
overrides, checks owned S6 declarations and scans local Lean/build inputs.

[observed] Build one target at a time with `LEAN_NUM_THREADS=1 lake build`.
The default target is `S6Final.Axioms`; rerun its reports with
`LEAN_NUM_THREADS=1 lake env lean -M 30000 S6Final/Axioms.lean`.
The image audit's macOS process guard stops each process before 38 GB.

[inferred] (orchestrator) One shared S6 receipt binds the generic source
theorem and all six instantiations to the complete local Lean source,
configuration and `.lsr` inventories, source export, independent checker and
its self-test result. From the repository root, use
`laser audit IMAGE --refresh --human` to rebuild/capture it, or `--check` to
compare fresh results. The existing five CLI images retain their independent
image/literal receipts and bounded kernel replays. The inline instantiation
is included in S6's statement/axiom audit; this package adds no inline literal
or deployment audit. S6's full-closure kernel replay is not claimed.
