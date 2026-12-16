# Command ownership and checks

Source the lane environment and run `./check.sh`. The group is in
progress. There are four source files and four Rust test files.

| Rust | K owner and boundary |
|---|---|
| verify.rs | verify.lsrk keeps the file range and current operation. The host resolves the file, checks the SDK manifest, runs the exact requested job and reports status. |
| main.rs | dispatch.lsrk selects the command and parses command-specific flags, retaining offsets into immutable argv. main.lsrk sequences calls, tracks the requested streams, rejects stale completions and handles broken pipes. messages.lsrk and report.lsrk choose streams and render lines. output.lsrk serializes source graphs and pretty JSON. The CLI adapter still uses Rust. |
| build.rs | options.lsrk parses build and preflight arguments. build.lsrk sequences compiler, widget, module, declaration and output requests. advice.lsrk selects, caps and orders diagnostics. The host supplies file and process completions. Report text and publication wiring remain in Rust. |
| build/ts.rs | ts.lsrk discovers the driver and validates bytecode. ts_request.lsrk filters source names and emits JSON. ts_reply.lsrk decodes replies and spans. ts_io.lsrk handles process status, lossy display and publication order. The response decoder uses the layout provider’s Rust-compatible quoted string renderer for type errors. |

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
