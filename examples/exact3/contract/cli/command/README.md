# Command ownership and checks

Source the lane environment and run `./check.sh`. The group is in
progress. There are four source files and four Rust test files.

| Rust | K owner and boundary |
|---|---|
| verify.rs | verify.lsrk keeps the file range and current operation. The host resolves the file, checks the SDK manifest, runs the exact requested job and reports status. |
| main.rs | dispatch.lsrk selects the command and parses command-specific flags, retaining offsets into immutable argv. main.lsrk sequences calls, tracks the requested streams, rejects stale completions and handles broken pipes. messages.lsrk and report.lsrk choose streams and render lines. output.lsrk serializes source graphs and pretty JSON. preview.lsrk decodes verified previews, their counts and diagnostics. The CLI adapter still uses Rust. |
| build.rs | options.lsrk parses build and preflight arguments. build.lsrk sequences compiler, widget, module, declaration and output requests. advice.lsrk selects, caps and orders diagnostics. The host supplies file and process completions. publication.lsrk chooses loan flags, names, sidecars and diagnostic codes. summary.lsrk emits grouped warnings and size summaries. |
| build/ts.rs | ts.lsrk discovers the driver and validates bytecode. ts_request.lsrk filters source names and emits JSON. ts_reply.lsrk decodes replies and spans. ts_io.lsrk handles process status, lossy display and publication order. publication.lsrk selects process error codes. The response decoder uses the layout provider’s Rust-compatible quoted string renderer for type errors. |

Argv and the execution request use NUL-terminated fields. Command
offsets refer to the original argument bytes. The SDK and canonical
path loans last until the job starts. A failed operation publishes
no partial path. Build sessions keep diagnostics and plan bytes
live through the last publication or refusal. Only the owner of a
successfully created temporary may ask for cleanup.

## Oracle

The verify harness runs the original file and a local recording
child. It captures the current directory and all arguments without
running a downstream Cargo build. The build option and dispatch
harnesses compile the parsing portions of the original source,
stopping before filesystem work. The TypeScript harness runs the
original driver code with a temporary local binary. It captures
request bytes and reports the publication list without installing
outputs. The advice harness calls the original cap and retirement
rules. The digests in oracle/vectors.sha256 cover generated K tests
including all expected outputs. The independent build state tests
supply success and failure completions, including failed writes,
renames and stale replies.

The integration observer runs three ledger tests, four refusal tests
and three warning tests from the pin. The installed TS tool pack is
absent on this machine. The original gated case reports its skip.
A separate probe submits its fixture writes, including the grant
and type changes. This does not verify tool-pack behavior. The
module root it/main.rs has no independent tests. Its module list is
included in the input digest. Test coverage is distinct from the
whole-crate adapter run.

## Joining the command to the host

Start with cli_main_begin. Repeatedly inspect cli_main_request, submit
exactly one completion, and reject it if cli_main_complete returns
false. Keep the session and its output document alive through the
last write. For the render request, use cli_report_row on the
provider's document and child rows, then cli_report_emit. Consume
state[0] as the stream and state[1] as the byte count, even for an
empty flush. The format check uses reply 117 with a successful format
result for a diff, or a failed format result for a diagnostic. In
verification mode cli_preview_verify returns the exit code and ordered
pairs of stream and end offset. In JSON mode use the exit code with
cli_pretty_reply. cli_graph_json serializes the graph in one loan.
The caller discards every unpublished prefix on a capacity failure.

For build, use cli_build_options and cli_build_mode before starting
cli_build_begin. cli_build_loan selects the held input, declaration
request mode, source plan, map and replay payloads. Complete operations
with cli_build_complete. On success, feed the supplied publication
items from cli_publication_item to cli_ts_sidecar when a module was
built. The owning publisher receives the primary plan and these
sidecars as one transaction. Local declaration replacement uses a
new temporary and releases the handle before renaming. Printable
diagnostic JSON already comes from the producer. Keep the original
byte order for cli_summary_join. For human output use cli_build_phase
and cli_build_warning_order, followed by cli_summary_scheme for a
coalesced colour finding and the web-only summary for the final row.
The driver or host supplies the underlying files, child process,
compile session, declaration generator and publisher.

The executable Rust adapter for the entire CLI still needs those
providers to be joined. These checks cover the command boundary.
