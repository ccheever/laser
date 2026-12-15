# Contract CLI shared K

Stage [shared.lsrk](shared.lsrk) unchanged alongside the modules below.
Import each record from its declaring file at every use. The records in
the frozen schema keep their v1 field order and widths. The operations
listed here are stable across groups and crates. New layouts get new
names. Files ending in `_test.lsrk` are clients.

IDs are u32 indices into the named owner's leased tables. The absent
ID is 4294967295. The caller owns the arenas for a single invocation,
keeps referenced objects live and publishes output only on success.
Never retain a descriptor or arena in a host handle. Discard a trapped
attempt. Run `./check.sh --shared` for the joined native and Wasm tests.

## Diagnostics

Use [diagnostics.lsrk](shared/diagnostics.lsrk) and the frozen
`CliCompileError` from shared.lsrk. The six IDs are pass, diagnostic
ID, message, span, optional file and related list. Empty lists have
real IDs. `CliDiagnosticBatch` has u32 fields `first, limit`. Its
indices start at zero relative to first. Consume a batch before
appending the next one to the same arena.

| Operation | Contract |
| --- | --- |
| `cli_diagnostics(rows, limit)` | Start an empty suffix at the current length. |
| `cli_diagnostic(phase, id, message, span, file, related)` | Construct one row. Only file may be absent. |
| `cli_diagnostic_push(edit rows, batch, row)` | Append in encounter order. Return false on invalid IDs, budget exhaustion or allocation failure. |
| `cli_diagnostic_find(rows, batch, id, span)` | First matching relative index or the absent ID. |
| `cli_diagnostic_attach(edit rows, batch, index, file)` | Attach an explicit file to an unlocated row. Refuse an existing file or missing index. |
| `cli_diagnostic_write(rows, batch, index, edit dst)` | Copy six words in schema order. Leave a short destination or missing index untouched. |

The producer owns its dictionaries. For an example with two warning
IDs, a borrowed syntax span table and message bytes generated in K,
see [the grants publisher](grants/publish_warnings.lsrk).
