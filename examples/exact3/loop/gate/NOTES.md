## For the lead

Please remove the seven gate placeholders from the parent ledger when merging
gate/coverage.csv. The combined driver still stops on inventory rows in both
ledgers before any tests. The gate group uses the unchanged LoSpan from
types.lsrk and lo_output_tail from shared/process_output.lsrk. Stage both
siblings and the vendored text module. The gate module puts the imports at
the start in the group join.

Receipts and dispatch are absent here. We need lo_receipts_step operations
1–5 for inputs, key construction, lookup, history and qualification, including
the owned tables behind LoInputs, LoKey and LoQualification. Publish the
selected LoCatalogUnit indices and the ordered command evidence and
completion flags for LoDispatch. Pass the receipt controls words to units
unchanged, using zero rows when absent. Please specify the table offsets
and which operation releases these loans after cancellation or publication.

For shared inventory cache IO, please add this projection alongside
LoQualification or name the equivalent shared declaration.

```text
pub record LoReceipt:
	key: u32
	completed_tests: u32
```

The key indexes a text span. The flag is zero for a missing field and is
omitted when false on write. The local adapter still reads the gate.rs
Receipt in Rust. Gate needs the typed reader and writer for this projection
and LoQualification. The private retention index needs no shared layout.

No actual dependent is present at the pin. The group compares all assigned
originals by name, including failures. See oracle/stock-failures.log.
No K wrapper around the full Rust gate is exported. The directory and
private-index step signatures and handle assignments are documented
in deps.lsrk and index.lsrk.
