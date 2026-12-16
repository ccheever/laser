## For the lead

The emitter imports context, compile_call, source_graph, source_table
and diagnostics from shared/. The file provider uses kind 1 and the
shared stage 10 for read followed by stage 11 for root, load, records
and lowering. The immutable raw path, canonical key and overlay triples
stay live across the entire request chain. Each completion also echoes
the operation in word 4, value ID in 5, stage in 7 and path ID in 8.
On refusal word 6 is the batch length. The file call exposes the first
error count but compile_path_for_rust must return the entire joined batch.

The ordered units, packages and consulted paths fit the published
records. For a K-only loader-to-lowerer handoff we still need a producer
lease for the parsed File, private path index, import edges, manifests
and bytes, package admissions, linked locals, endorsed declarations,
watches, views, design source, motion sites and variable fallbacks of
sources::Sources. cli_graph_seal publishes ranges and cli_source_table
holds five IDs per unit. Neither provides a handle to those additional
loader products or invokes compile_loaded. The current standalone
boundary retains them in the producer. No emitter code interprets them.

For tests/it/typescript.rs the unmapped compile_path_source_all adapter
passes the supplied entry as a contract overlay. Kind 3 stages read
and compile (operations 21 and 31). The caller keeps the producer's
complete diagnostic list through publication. The same path as the
entry is the only key in this adapter. Request 27 checks the design
overlay before disk. Mapped compilation stays with the driver group.

I rechecked the driver and command groups after the second audit.
The driver now publishes cli_compile and cli_compile_path_source_all
as request constructors. [The dependency probe](oracle/driver_cases.py)
uses the driver's stage.py and compile.rs directly. Kind 0 reaches
stage 12 for text and kind 4 reaches stage 11 for a supplied source.
The refusal tests need the actual parse, analysis and lowering results,
including error IDs and edit messages. One case needs the runner to
boot, read the view and dispatch clear. Those producers still run
in Rust. None of these tests calls an emitter. The command group
still lists src/main.rs, src/build.rs and src/build/ts.rs at rung 0.

The remaining gap in tests/it/typescript.rs is the command interface. To replay the two CLI
tests completely, the join needs the parser for types and build,
status 2 on missing operands or unknown flags, the stdout versus -o
selection, unchanged-file comparisons for --check, last-good file
retention on refusal, build --json and the changed-declaration notice.
The published compile turn returns a plan or errors. It has no argv,
file transaction, stdout, stderr or command exit status. The command
group's src/main.rs and src/build.rs still own these. The shared
declaration publisher alone cannot evaluate those cases.

The emitter takes a synchronous view of a plan
under an active lease. The first byte of a successful write discriminates
Ok (0) from Err (1), followed by UTF-8 without a terminator. See order,
oracle/join.py and oracle/adapter/view.rs for the join and table columns.
The group vendors base 007 and the plan runner queries and opcode layout.
Deduplicate those dependencies when joining the crate.

cli_emit_resume takes request kind 0 for compilation, 1 for a design
path and 2 for design text. Use immutable nine-word completion rows.
Echo the session, generation and zero-based sequence in words 0–2.
Word 3 is zero on success and one on refusal. Word 6 after loading
contains the module count. Discard call-local slices before each effect.

| Op | Requested operation |
|---|---|
| 21–23 | read_source, app_root, sources::load |
| 24 | modules::records for the zero-based module in word 4 |
| 30 | cli_emit_records sorts and deduplicates the names |
| 25 | compile_loaded with Web in word 5, no captures or GPU check |
| 26–28 | design path, read bytes, validate UTF-8 and parse Forma |
| 29 | cli_emit_exports projects the parsed list in order |

Zero finishes, 1 requests more space, 2 publishes an operation, 10
propagates the owner’s failure and 11 rejects invalid history. The
standalone build executes the dependency calls in Rust. A modules
adapter can implement op 24 with cli_module_query op 4. The order
operation takes UTF-8 bytes, offsets including both endpoints and
initialized output IDs. The result indexes the original names.

The published ts_nodes module covers the emitter callback. No new
shared layout is needed. Stage it as lead_ts_nodes.lsrk alongside
the other lead imports. Plan summaries borrow the existing ranges.
The standalone scratch installation replaces the Checked callback
in symbols/types.rs with [a raw loan](oracle/adapter/checked.rs).
In the combined crate the symbols group should provide that loan.
The owner still supplies the shape map, aliases and enum_record_fields.
Send the original field labels, even for a tagged enum.

cli_emit_editor takes a string-only packed view, a u32 response stream,
the body flag and two output buffers. The original name dictionary
includes the prior names indexed in table 10. Each response is the
requested ID, raw tag, name ID, alias ID, count and that many label IDs.
Absent names and aliases use UINT_MAX. Tags 0–6 are number, bool,
string, unit, option, list and record. Tags 7–10 are number ID,
string ID, enum and tagged enum. Higher tags are unsupported.
Keep child handles in append order, starting with root 0, one for a
container element or one per record field. Enum strings have no children.

On -5-i append the owner response for i. On -4 the type cannot be
written. On success or -4 consume found[0] pairs of child ID and
selected name ID from found[1..] in discovery order. The caller keeps
the corresponding handles and spellings with Noted. Pending and short
results publish nothing. The Plan path resolves aliases through
cli_emit_alias. Pass tagged dependency errors to cli_emit_invalid.

The standalone install builds a single rlib. In a combined build join
emit.rs and libemit.a with the other bindings, retain the shared wrapper
and apply the substitutions in oracle/adapter/install.py in scratch.
See [BLOCKERS.md](BLOCKERS.md) for the missing driver tests. The brief
counts 2,552 lines. The lead inventory includes one more line per file.
