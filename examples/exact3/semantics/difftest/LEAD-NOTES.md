# Contract difftest integration

All ten groups have code. The lead took each remaining row individually
and kept the published assignments and dependency order. A state of
`lead` means the group remains blocked with partial ownership. See
[the report](REPORT.md) for blockers and [the ledger](aggregate.csv)
for each remaining Rust responsibility.

[The plan](PLAN.md) and [shared declarations](shared.lsrk) remain frozen.
The round trip exercises 42 record types and 194 fields on four builds.
Group sources are joined in GROUPS.tsv order. Each group can declare
an explicit `order` and additional sibling `imports`. The root stages
the two provider type files, the base snapshot and the Exact Num
helpers used for observation formatting. All copies are checked against
the integration tree.

## Calls across groups

* Generator and walk consume the K RNG. The final public stream check
  still exercises weighted selection through the original public API.
* Driver renders typed values. Scripts and properties use captured and
  live traces. Rust retains the live session and delivery loop.
* Compare provides the scheduler, projections, ordered path indices,
  corpus, companion, shrink and gate logic. Validation reuses line
  splitting. Verification reuses path ordering.
* Commands dispatches to the original jobs with those adapters active.
  The scratch binary and library share the generated interface. The
  gate still fingerprints the original source directory.
* Preserve the Caltrain assertion and all opt-in checks. Do not refresh
  the recording to address an integration failure.
