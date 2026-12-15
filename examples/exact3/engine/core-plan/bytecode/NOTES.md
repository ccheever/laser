## For the lead

The two group paths have 1,000 and 209 lines. No schema edits needed.
The group join now takes all plan declarations from combined.py,
including plan_code_fit and PLAN_CODE_BAD_ROW. The standalone join
selects those same declarations from unchanged vendor copies. The
native library imports the three frozen Cp records from a sibling.

At 57ddbe47c the full join fails with `duplicate Lean function 305`.
The join has 20 duplicate names with or without bytecode. The links
and display manifests now supply the same providers that the parent
added for the previous missing-name failure. In oracle/combined.py,
remove the two blocks beginning `if "display" in landed:` and
`if "links" in landed:` before the shared whitespace block. Keep the
group manifests. Dropping the manifests' providers instead loses
base_float, which links/columns.lsrk imports.

The scratch copy of that change at 57ddbe47c passed all seven
steps with compiler 2f0700f0. The schema probe imported 90 records
and 473 fields. The ten-group verifier approved 2,402 sites with
2,621 residual. The library, CpSizeIndex and CpSession built and
linked with every archive member loaded. join-probe.json records
the commands and source digest. The parent is unchanged.

### Coverage correction requested from the lead

Under WORKAROUNDS R6 remove the two copied entries for
engine/core-plan/src/code.rs and engine/core-plan/src/queries.rs
from the parent coverage.csv. They currently say partial and untouched
respectively and conflict with the bytecode group's authoritative
rows. Keep both paths only in bytecode/coverage.csv. The parent is
outside this writer's assigned directory.

## Joining callers

Use cp_bytecode with the validated plan columns in oracle/adapter/tables.rs.
No scratch is retained. See README.md for result windows and operation
numbers. The callback cursor and test-only charge are independent of
the plan loan. Match the existing guard flags in the low 32 bits.

The integration test preserves the pinned census failure. Record the
nonzero group exit even if the stock and overlay outcomes match.
