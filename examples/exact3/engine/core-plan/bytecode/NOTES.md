## For the lead

Use 1,000 lines for code.rs and 209 for queries.rs. No frozen record
changes requested. The group manifest assumes the lead supplies CE_BAD,
CE_SPACE, CE_WIDTH, ce_instruction, base_scalar and base_validate once.
The selected provider fragment supplies base_compare and the subset of
plan needed by bytecode. Its text is checked against the unchanged
vendor files in oracle/join.py. Use join.txt in order.

At 404779dbb, oracle/combined.py joined ten groups without duplicate
symbols. The index, bytecode and session library passed the release
Lean build with 1,012 of 2,466 sites approved. The ten-group library
failed with exactly the same diagnostics with or without bytecode.
The missing symbols are in links/columns.lsrk and display/{common,
promotions}.lsrk. In the parent combined.py, before the joined fragments,
supply the following declarations once from the parent vendor tree.

1. vendor/base/004/fields.lsrk
2. vendor/base/004/number.lsrk with the fields import removed
3. vendor/base/004/radix.lsrk
4. The PLAN_CODE_LAYOUT constant from vendor/plan/code/layout.lsrk

I tested that order on a scratch copy. The ten-group release library
then built with 1,642 of 3,440 Lean sites approved. No other group's
files were changed. This probe covers the library, excluding owners.

## Joining callers

Use cp_bytecode with the validated plan columns in oracle/adapter/tables.rs.
No scratch is retained. See README.md for result windows and operation
numbers. The callback cursor and test-only charge are independent of
the plan loan. Match the existing guard flags in the low 32 bits.

The integration test preserves the pinned census failure. Record the
nonzero group exit even if the stock and overlay outcomes match.
