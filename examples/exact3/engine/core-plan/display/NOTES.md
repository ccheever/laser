## For the lead

No shared record changes requested. Use [join.txt](join.txt) in order.
The lead now supplies PLAN_CODE_LAYOUT, base_padded, base_hex_digit,
base_scalar, base_validate and base_whitespace. The display manifest
lists only the 13 production fragments. The isolated build supplies its
own vendor snapshots. See [README.md](README.md) for operation numbers,
buffer lengths and the scope cache lifetime.

### Duplicate providers after the merge

At 57ddbe47c plus the display work the combined source has 30 duplicate
names, all outside display. Both verification and the release library
build report `duplicate Lean function 198`. I verified the following
change in scratch. It leaves all group files untouched.

1. In the combined build skip bytecode/vendor/selected.lsrk when the lead
   supplies the plan, source and comparison declarations.
2. Keep links/vendor/base/004/fields.lsrk and number.lsrk. Drop the lead's
   partial fields and number declarations in the links branch of
   combined.joined. The full copy provides base_float to links/columns.lsrk.

The resulting ten-group library built with 2,388 of 5,011 sites approved
and 2,623 residual checks. This is a scratch build only.

### Coverage

The display [ledger](coverage.csv) is authoritative for the three assigned
paths. The root coverage.csv still has placeholders for display_scope.rs,
style_selection.rs and tier2.rs. To satisfy the one-row rule, remove those
three rows from the lead ledger and have combined.groups read sizes from
the group ledger or GROUPS.tsv's upstream inventory. The current groups()
uses the root ledger as the only source of sizes.

The pin's census still fails. Stock Rust, observer and adapter emit identical
candidate ledgers. Keep the fixture set and the assertion unchanged.
