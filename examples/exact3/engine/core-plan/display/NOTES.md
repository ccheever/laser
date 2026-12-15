## For the lead

No shared record changes requested. Per LEAD-NOTES.md the [manifest](join.txt)
now supplies the plan layout and base radix snapshots before the 13
production fragments. The lead supplies base_scalar, base_validate and
base_whitespace. The isolated build uses its own text snapshot.
See [README.md](README.md) for the call table and workspace lifetime.

### Combined build at 9a723f226

The earlier bytecode conflict is resolved. The current join raises

    ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk

The first four lines of sites/vendor/schema/selected.lsrk declare SC_NONE
and sc_flag, also in native/vendor/join0.lsrk. With these supplied once,
base_read_decimal is missing in the links and native code. I verified this
recipe on a scratch archive, keeping display unchanged.

1. Omit the first four lines of sites/vendor/schema/selected.lsrk in the
   combined graph when native supplies the two declarations. Keep sc_node
   and sc_computed.
2. In the combined graph replace links/vendor/float.lsrk with
   links/vendor/base/004/fields.lsrk followed by
   links/vendor/base/004/number.lsrk. These include base_float and
   base_read_decimal. Leave the individual group snapshots intact.
3. Use the system linker for the schema import test on macOS 27.
   I ran `CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld ./check.sh joined` in scratch.

All seven steps passed with compiler 2f0700f0. The schema had 181 approved
sites with no residuals. The import probe passed. The ten-group join had
4,243 approved sites and 4,251 residual checks. The library, CpSizeIndex,
CpSession and final native link all succeeded. The source changes above
are confined to scratch.

### Coverage

The display [ledger](coverage.csv) is authoritative for the three assigned
paths. The root coverage.csv still lists display_scope.rs, style_selection.rs
and tier2.rs, with stale coverage on the first two. To satisfy the one-row
rule, remove the three rows from the lead ledger and have combined.groups
read sizes from the group ledgers or a separate upstream inventory. The
current groups() uses the root ledger as the only source of sizes.

The pin's census still fails. Stock Rust, observer and adapter emit identical
candidate ledgers. Keep the fixture set and assertion unchanged.
