## For the lead

No schema changes requested. The bytecode manifest now supplies
base_compare, the checked plan reader (including plan_code_fit and
PLAN_CODE_BAD_ROW) and source predicates as assigned in PLAN.md.
The group checks the projection against unchanged vendor snapshots
and imports the three frozen Cp records in the native archive.

At 9a723f226 the parent join rejects SC_NONE in both
sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk.
sc_flag also appears twice. This happens with or without bytecode.
Selecting one copy of those identical declarations reveals missing
base_read_decimal, base_padded and PLAN_CODE_LAYOUT. Only the lead
or the groups concerned can change their manifests.

I tested these selections in scratch with the updated parent harness.

1. When native is present, omit the SC_NONE and sc_flag prefix of
   sites/vendor/schema/selected.lsrk. Keep sc_node and the rest.
2. In links/join.txt replace vendor/float.lsrk with
   vendor/base/004/fields.lsrk followed by vendor/base/004/number.lsrk.
   The latter also defines base_float.
3. Before common.lsrk in display/join.txt add vendor/plan/layout.lsrk
   and vendor/base/radix.lsrk.

All seven steps passed, including the ten-group verifier with 4,246
approved and 4,251 residual sites, the library, CpSizeIndex, CpSession
and the full native link. join-probe-synced.json records this scratch
diagnostic. No shared files changed.

### Coverage correction requested from the lead

Under WORKAROUNDS R6 remove the two copied entries for
engine/core-plan/src/code.rs and engine/core-plan/src/queries.rs
from the parent coverage.csv. Both tables now agree on status and
line count. Keep both paths only in bytecode/coverage.csv. The
parent is outside this writer's assigned directory.

## Joining callers

Use cp_bytecode with the validated plan columns in oracle/adapter/tables.rs.
No scratch is retained. See README.md for result windows and operation
numbers. The callback cursor and test-only charge are independent of
the plan loan. Match the existing guard flags in the low 32 bits.

The integration test preserves the pinned census failure. Record the
nonzero group exit even if the stock and overlay outcomes match.
