# exact-cli ownership and file split

[GROUPS.tsv](GROUPS.tsv) assigns each of the 64 files at Exact3 fa6a2bcc
to one writer, including build and test support. The lead owns this
directory's metadata, [shared.lsrk](shared.lsrk), shared/, manual/, parse/, fix/, launch/, process/, feedback/, dev/ and the joint driver.
Catalog, admission and release inherit the existing implementations
and their local checks. See [EXPORTS.md](EXPORTS.md) for the shared
transfers and [SEAMS.tsv](SEAMS.tsv) for adoption status. Each other writer owns the directory named by its group, including
its tests, vendor copies, evidence, report and check. Leave op/ and
governs/ alone. They are distinct crates. Each group keeps its own
coverage sheet. Run python3 -B oracle/coverage.py after merging.
It replaces placeholders and inherited evidence with the current
group rows, resolves K paths and checks the 64 paths against the pin.
The root sheet is the aggregate. Count each path once.
Request shared changes from the lead. Never make a private schema copy.

## Frozen v1

Use Xcli for types, xcli_ for functions, XCLI_ for constants and
test_xcli_ for tests. Include the group in private names. This avoids
the Contract CLI prefix. Stage the unchanged shared file beside each
consumer in scratch. Import the flat numeric records by name. The
compiler accepts all 13 declarations in both consumers. The
[record experiment](oracle/records.py) imports five functions per type.
A provider returns a record and receives one as an argument. A second
module checks every field in both directions, 67 fields in total.
At 335a4d45 all 13 cases also edited each field in a sibling module
and verified that a copy pushed into a borrowed arena retained the
old values. All three arms passed. The record slice wrappers compile.
On Update 7 the same probe edits a one-element array of each imported
record through a sibling call. Keep larger arrays in caller storage. Import those records
and public helpers directly instead of joining their declarations.
Use scalar and slice interfaces at the external ABI. Shared sums use the numeric tags documented there, in Rust
declaration order. Private state with invariants stays in its module.
Join files in dependency order for private helpers, sums, owner
methods and exports requiring a single ABI. Keep the certified
diagnostic reader with its reachable callees. On 3214567e a caller
cannot certify no_alloc across that import. The lead recorded a
two-file reproducer under Friction in BLOCKERS.md. Stage each shared
declaration file once and import it by name. Never join a second
copy of a dependency's types. See [the record import
trial](../../../llp/0040.001.000-native-record-imports.rfc.md).

* A table loan is immutable. Bytes 0..3 are reserved. XcliGrammar starts
  at 4. Its fields and the other records are packed little endian in
  declaration order, without padding. A reference is a u32 offset from
  byte zero, with 0 absent. Text is a u32 length followed by UTF-8 bytes.
  Lists hold a u32 count then that many u32s. Starts and effects are
  values, all other list entries are offsets. The handler field holds
  the operation ordinal for static dispatch. Boolean fields are 0 or 1.
  The catalog validates incoming tables, including lengths and tags,
  before publishing. Rust typed callers may lend equivalent checked
  records, including synthetic test grammars. A caller keeps loans live
  only through the call. OS strings stay raw until the decoder accepts
  them. Never retain a slice across suspension.
* Renderers take a table slice, a row offset when needed, and an edit
  byte slice. Return the u64 byte requirement, including when short.
  Publish only if it fits. Readers can rerun with an exact loan.
  Rows refer to grammar storage, never renderer storage.
* Handlers accept the exact-op request tuple as UTF-8 JSON and produce
  its outcome tuple, using the unchanged op and diag codecs. A pending
  host step uses xcli_GROUP_step(request, history, edit state, edit dst)
  returning a u32 status. Request, history, state and dst are byte loans.
  State starts zeroed and remains private to K. History is a list of
  XcliCompletion offsets. At dst offset 4 put XcliStep. Root points to
  the result, refusal or XcliEffect in dst. Use the record layout above
  also for binary payloads, with byte lengths. A short step header
  returns 3 with no publication. Progress counts accepted completions,
  remaining counts unused bytes, bytes gives the required storage.
  Use group-local action codes. Document the operation and completion
  fields with each shim. One OS operation per action.
* The invocation owns generation and sequence. Match both before
  consuming a completion once. Replay the transcript after a grow,
  never the effect. K decides reserve, publish, cancel, retry and close.
  The host supplies disjoint initialized backing, performs the requested
  primitive and retains kernel handles until K orders release. On trap
  discard the unpublished invocation and treat charge as unknown. A
  completed file rename survives interruption. Observe it before retry.
  Follow the [filesystem](../filesystem/README.md) history and
  [delivery](../delivery/README.md) publication rules.

## Writers in dependency order

All groups can start against the frozen interface. Dependencies name
the order for integration. Catalog can borrow the packed table in
oracle/grammar.bin and start with schema and version. Process can use
typed exact-op fixtures for rendering, stream errors, invocation and
receipt work while handlers are landing. Final integration joins all
producers before process. Host effects and
unavailable foreign bodies must stay explicit in each group's ledger.

| Directory | Rust lines | K exports and publication lifetime |
|---|---:|---|
| manual | 1,807 | xcli_word, xcli_writes, xcli_usage, xcli_top, xcli_verb, xcli_parser_refusals, xcli_total_bytes, xcli_page. Each call owns its cursor and scratch until it publishes the exact byte count. |
| parse | 1,143 | xcli_line, xcli_parse, xcli_target_at. Take a table, argv list and file completions. Resolve requested paths at the caller’s cwd. Line owns text, starts and tokens. Parse owns argument and flag maps and ordered findings until it publishes a row and request or refusals. Release scratch together. |
| catalog | 902 | xcli_catalog, xcli_input, xcli_output, xcli_help, xcli_operations, xcli_explain, xcli_version. Validate the table, freeze a read-only grammar and static handler mapping, own schema construction and output until publication. Consume parse diagnostics and manual text. |
| fix | 1,835 | xcli_fix, xcli_fix_step. Use manual and parse for byte writers and catalog for the unchanged diagnostic revision and edit planner. Own record order, edit grouping, file identity, temporary names and handles through independent rename or cleanup. Derive all projections from the decided items. |
| admission | 1,717 | xcli_check, xcli_fmt, xcli_module and xcli_admission_step. Use the parser and manual transfers, the catalog diagnostic helpers and the fix path comparator. Own the overlay set, admission sites, edits and module worklist through final findings or atomic file commits. Drop overlay loans on exit. |
| dev | 3,364 | xcli_dev, xcli_dev_step. One run owns runner, raw mode, active build, routes, connections and watch generations. Publish successful builds atomically. Retire snapshots after the last reader, restore terminal on shutdown. |
| feedback | 3,641 | xcli_feedback, xcli_feedback_step, xcli_record_cli_exit. Own consent, salt, redaction, locks, session sequence and outbox. Release locks after publish or abort. Keep unsent records on failure. |
| release | 1,773 | xcli_setup, xcli_build, xcli_push, xcli_symbolicate, xcli_migrate, xcli_update, xcli_verify, xcli_wait, xcli_why, xcli_release_step. Use the shared manual grammar, parser packet writer, catalog JSON cursor and fix oracle. Own plan, host selection, revision, staging, replay and cleanup. Foreign package and session owners release their leases. |
| launch | 1,009 | xcli_entry, xcli_launch_step. Own mode selection, parts, executable search, invocation arguments, session handles and exit status. Release after join or refusal. |
| process | 1,868 | xcli_run_os, xcli_run, xcli_render, xcli_emit, xcli_process_step. Own invocation, receipt, strictness, panic reporting and output choice through flush or final failure. This writer links all handler families. |

Unmodified tests stay Rust. The group owning the test file is responsible
for harvesting every case even where a case invokes another group.
The downstream process check uses exact-session-verify's cli test via
EXACT_VERIFY_TEST_BINARY. No Cargo package depends directly on exact-cli.

The supplemental transfer file now has 21 records and 86 fields.
XcliTransferPage and XcliBufferError extend the prior set of 19.
The original 13 types and all previously published transfers keep
their layouts.
See EXPORTS.md for the ownership and lifetime of each result.

## Combined check

The root check reads GROUPS.tsv in dependency order. Each landed group's
check runs sequentially in a private workspace. The manual runs through
the root driver even after a group failure. A failure remains nonzero.
Run `./check.sh build` for the two release builds alone. The driver
reads each group in table order, stages its imports and joins the
implementations in a temporary directory. Both the native archive
and wasm32 module must build with Lean. Missing groups and failed
verification stop the build. Each function in the native ABI headers
must survive Wasm linking. Node reads the export table without
instantiating the module. This path runs no probes, tests or
Cargo commands and leaves the evidence files unchanged.

Use `./check.sh join` to add the shared record and module tests and
refresh `joined-targets.json`. For the single binding file, give the group a
join.list of relative K paths in dependency order. Use imports to list
one provider filename followed by its imported symbols per line. Direct
imports in K also work for the staged shared and base modules. Absent
a manifest, the driver tries the top-level K implementation files in
name order. Include every top-level group file that declares
`@export_abi`. The driver rejects missing exports even when the only
caller is the host. Keep independent providers in their own modules. The full
check records source paths and group results in joined.json.
