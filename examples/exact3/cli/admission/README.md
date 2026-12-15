# Check, format and module commands

The invocation owns the request, original bytes, private result, effect
sequence and completion storage through publication. The host holds OS
handles until K asks to close them. A short result is never published.
Retry a pure call with a larger loan without repeating the host effect.

| Rust entry | K interface | State owned by K |
|---|---|---|
| check::run and read_bounded_stdin | xcli_check and xcli_check_read | Input mode, limit, compilation request, diagnostics, fixes, holes and totals |
| check_overlays::read | xcli_check_buffers | Editor paths, sources, extension and duplicate checks through session publication |
| check_admit range and finding functions | xcli_admit | Admission sites, ordered spans, repairs, severity and reporting |
| fmt::run and write_atomic_source | xcli_fmt and xcli_fmt_write | Target, format mode, span, revision, outcome, exclusive sibling and first write failure |
| module::run, inspect and create | xcli_module and xcli_admission_step | Host and slug selection, manifest, receipt, source bytes, reservation, replacement and cleanup |

The table describes the interface worklist. See the root coverage.csv for
implemented paths. All sources use the same shared.lsrk declarations
as the other groups. The joined build supplies the command transfer
writer, path component comparison and unmodified diagnostic helpers.
Rust tests stay in the Exact3 tree. The integration driver uses a
disposable copy.
