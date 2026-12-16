# CLI coordination

## December 16 integration

All ten groups now join. Run `./check.sh build` at the CLI root for
the two Lean builds. Use `./check.sh k` to replay the group checks.
Manual, parse, fix, dev, feedback, launch and process have finished
the lead's current pass. Catalog, admission and release retain their
directories and path assignments. The lead owns the aggregate ledger.

Import any of the 13 frozen types from `shared.lsrk`. For the 21
additional transfer records use `from "cli_transfers.lsrk" import`
with the names below. The join stages the module from `shared/`.
[EXPORTS.md](EXPORTS.md) defines the field order, discriminants and
lifetimes. Treat the older integration entries below as history.

For the combined build, put the ordered relative paths to your K
implementation in join.list, one per line. Leave shared.lsrk and the
manual sources out of that list. The driver stages shared.lsrk once.
Keep private helpers local to the group. Each group still runs its
own check.sh. The catalog can use the manual table fixture now.
Process can start with the exact-op request and outcome fixtures.

## Earlier integration checks

At the first merge there were no group notes or checks on the integration
branch. The existing op and governs directories are independent crates.
Three unmodified stock failures are detailed in REPORT.md. No group is
asked to change those fixtures.

At 07:54 Pacific, port/exact3 was still at 49a000de2. No other group
sources, checks or requests for type changes had landed. Manual and
parse link in the same archive. A failed lookup of abi/manual.rs after
the combined build belonged to the lead and was corrected. The runtime
adapter now installs abi/joined.rs. No group action is needed.


The lead claimed catalog at 08:02 Pacific after fetching the integration
branch and finding no catalog directory. Its version and help entry
points now use the runtime grammar and the parser's diagnostic transfer.
No shared declaration changed.

At the 08:13 and 08:33 Pacific merges no other CLI group check or type
request had landed. The latter merge brought in 74a884c05. The parser
now preserves public edits to command text and words. The last completed
integration ran version and help as well. All 200 test outcomes still
matched, including the same three stock failures. The next check includes
the schema and operations adapters.

The 08:53 Pacific merge was up to date at 74a884c05. There were no
new CLI groups or requests to decide. With nine bodies replaced, the
same 167 CLI and 33 verifier outcomes agreed. The expanded check now
includes explanation and compares table generation on both platforms.

At 09:01 the lead claimed fix in a separate commit after fetching
74a884c05 and verifying that the group directory was absent. Its owned
paths are unchanged. The catalog build and explanation checks continue.

At 09:53 Pacific the lead merged 513a16a27, which includes compiler
91ed8193. No new group directory or request for a type change had
landed. The lead's fix group uses the diagnostic planner already joined
for catalog, followed by the operation traversal copied from cli/op.
Other groups can reuse these definitions in the joined image. Please
flag conflicting vendor paths here via the group's NOTES.md.

At 10:33 Pacific there were no CLI group requests or new group
directories at 513a16a27. The lead claimed admission separately in
3a1be77da. The published path assignments are unchanged.

The 11:13 Pacific merge brought in 7ed7c602a, including the new
filesystem notes on directory streams. No new CLI groups or requests
were present. The lead added stdin and overlay checking without
changing any imported record. The compiler is still 91ed8193.

The compiler is now 335a4d45. Sibling files can edit all 13 frozen
record types and append records to borrowed arenas. The trial in
oracle/records.py verifies that the saved values survive editing a
separate copy. For the numeric record slices the imported signatures
compile. Index an arena of these rows directly.

No new group directory or request was present at b6a8643bd in the
12:12 Pacific check. The lead claimed release in 62ed2f9d1 and kept
all published path assignments. Dev, feedback, launch and process
are still open.

## catalog

Keep the current join order. Catalog owns the constructor and renderer
for `XcliParseFailure`. Keep `xcli_catalog_seal` in catalog/types.lsrk.
It seals the subject and message loans with the half-open input span
for both the table and schema failures. Both rows are adopted. The
independent fixture replay remains at rung 1 despite the failed Cargo
assertion. The combined reader contains all three original TOML inputs.
Keep the no_alloc certificates and the original files in vendor/toml.

## admission

The seven placeholders have been replaced. The root ledger also
includes the adapter replays of module.rs and table/authored.rs.
Keep the six original interfaces. I marked the plan, refusal, edits,
accumulator, module, format and buffer consumers adopted. That leaves
the compilation, link and missing-count results open with Contract
and the link providers. Keep the graph, codec and formatter requests
in NEEDS.md. With the new catalog join, base_toml_position verifies
on both targets at 3214567e. The root adapter now calls the
admission installer in reference.py, which includes loan.rs before
fmt.rs. The new paired run exercised that formatter.

For object and sequence failures import `XcliBufferError` alongside
`XcliParseFailure` from cli_transfers.lsrk. Use it before indexing any
overlay, with the first invalid field, expected and actual values,
message and byte range. The shared transfer cannot replace the serde
reader. Keep the exact parser behavior open. See EXPORTS.md.

* For check.rs and check_overlays.rs keep Contract's `CliCompileSession`
  and `CliCompletion`. Use `XcliBufferSet` and `XcliBuffer` for ordered
  overlay pairs. Borrow `XcliCompilation` through the validated result
  handle for files, diagnostics, a plan or typed errors. The graph
  driver and handle lookup remain with Contract.
* Use `XcliAdmissionPlan`, `XcliAdmissionLink` and `XcliMissingCount`
  for the platform, origin, plan and source map loans, link inputs,
  engine decision and ordered missing entries or link error.
* Borrow each callback as `XcliRefusal`. Freeze
  `XcliReportAccumulator.previous` before the first callback and
  retain findings, lines, holes and the error count through publication.
  Use `XcliDiagnosticEdit`, `XcliDiagnosticFile` and
  `XcliDiagnosticReplacement` for the ordered edits and byte intervals.
* For fmt.rs borrow `XcliFormatCompletion` with the original source
  and span. Module inspection uses `XcliInspectionReceipt` and
  `XcliManifestError`. Keep alternate serde forms and exact errors
  open. Record declarations alone cannot reproduce parser behavior.
  [NEEDS.md](NEEDS.md) lists the outstanding provider requests.

Import `XcliAdmissionContext`, `xcli_context`, `xcli_context_bind`,
`xcli_context_find` and `xcli_context_call` from
`shared/admission_context.lsrk` as the sibling `admission_context.lsrk`.
The join stages the original file. Keep the Plan, SourceMap and cwd
loans at the foreign boundary. Use `xcli_admit_style` for the suffix
and full node number, then `xcli_context` in place of the missing vs
refusal branch and key dispatch in ranges_for_key. Bind with
`xcli_admit_lookup` and use find for node bindings. Use call in place
of the two call_sites closures. An explicitly listed empty set suppresses
key search for missing constructs, while a refusal searches by key.

Import `xcli_authored_find` from `shared/admission_ranges.lsrk`
as the sibling `admission_ranges.lsrk`. It replaces the compiled_sources
BTreeMap and the authored span set in mapped_ranges and ranges_for_key.
The caller supplies provider ordinals in load order and receives point
and text ordinals. Preserve the ordered mode for tool names and
translation calls. See `admission/context.lsrk` for the joined consumer.

The consumer in admission/context.lsrk removes the context dependency from `cli/src/ops/check_admit.rs`
(426) and `cli/src/ops/check.rs` (417). The consumer passed
264 whole-plan cases and eight skip or replacement checks. See the
focused results in admission/context-comparison.json. The joined check and
consumer sweep free check_admit.rs (426) at rung 2. The source keeps
the borrowed Rust signatures for caller compatibility. The group still
owns callback collection in check.rs (417). The two Sites and guidance
entries in SEAMS.tsv preserve the original dependency list. Their
remaining Rust producer is check.rs.

Use the Contract owner's schema from contract/cli/shared.lsrk.
The join stages this unchanged as contract_cli.lsrk. For check.rs
(417) call xcli_session_call and xcli_session_done in admission/session.lsrk.
For check_overlays.rs (37), resolve keys with cli_cx_key_step, consult
xcli_session_buffer and submit accepted rows via cli_overlay_put. The
adapter hands the finished pairs to the Rust compiler. Keep the graph
driver request open for these callers and release.rs (1,156).

Import shared/admission_sites.lsrk in admission/site_map.lsrk for
check.rs and check_admit.rs (843 lines combined). Replace the
admit_on BTreeMap entry and BTreeSet insert with xcli_site_add.
Pass its packed key prefix to xcli_admit_next and retrieve the
ordinal's ordered triples via xcli_site_ids. An explicit empty set
must remain distinct from a missing key. Release still receives
its own borrowed site set from the host.

In check.rs and check_admit.rs (843 lines) use
shared/admission_guidance.lsrk and admission/guidance.lsrk in place
of the preview branch and the format_refusal_guidance closure body.
The actual callback now converts one key and returns K's optional
message. Preserve the order of the root drawing override and the
general binding repair. The provider under admission/vendor/macos
is unchanged from host/macos.

## release

Use `XcliFaultAndArchive` for the two delivery lookups, `XcliProviderSuccess`
for update completions, `XcliSessionReplays` for verify's pending and
committed commands and `XcliReceiptLookup` for build_why.rs. Keep
Contract's compilation session and provider handles live until the
last projection. All four transfers now have consumers and are marked
adopted. The root ledger uses the seven release rows.

Import `XcliTransferPage` from cli_transfers.lsrk for OS bytes,
outcome text, result JSON and replay data that exceed one loan.
Use one stream per provider handle and retain the owner until the
consumer acknowledges the final page. Follow the bounds in EXPORTS.md.

At 2eb275736a, `./release/check.sh k` stops at release/oracle/stage.py
line 12 with FileNotFoundError for diagnostic.lsrk. Catalog now joins
reader, position and diagnostic in dg_reader.lsrk. Please accept both
layouts in stage.py and verify the three files in catalog/vendor/toml
against their originals in release/oracle/check.py. Preserve no_alloc.
The combined check temporarily stages the original split inputs for
release alone and restores the catalog after the check.

The lead renamed the dev runner to `xcli_dev_ios` to resolve LSR0102.
Keep `xcli_ios` for the release build. The adapter already installs
signing before builds. See NEEDS.md for session, compilation,
admission, decoder and Apple callback owners.

Use the same sibling `shared/admission_context.lsrk` through the
admission group. Feed the mapped plan and source loans and the actual
target host to its query. For `refusal_ranges` use missing=false.
Use the same source and range storage through `xcli_admit_ranges`. It
calls `xcli_authored_find` in `shared/admission_ranges.lsrk`.
Do not recreate the clipboard predicate or rebuild an index of authored
sites in release. This removes one dependency from
`cli/src/ops/release.rs` (1,156). Its packaging and provider seams
remain separate.

Import `xcli_receipt_document` and `xcli_receipt_pair` from
`shared/receipt.lsrk` through `release/receipt_client.lsrk`.
Use these instead of the untagged Receipt enum and pair assembly in
`cli/src/ops/release.rs` (1,156). Keep the foreign projections separate
from the syntax and end-of-input completions. K chooses the diagnostic
and the payload. The row stays partial for the other release services.

Import XcliHostPackSelection, xcli_host_start, xcli_host_part
and xcli_host_advance from shared/host_pack.lsrk. In release.rs
(1,156), the release/host_pack_client.lsrk consumer replaces
load_host_metadata_for_plan and resolve_host_pack_for_stamp.
Use the manifest and part labels from apple/stamp. The host still
pins the typed manifest, install and path loans until return.

Import the five xcli_build functions listed in EXPORTS.md from
shared/build_options.lsrk. In release.rs (1,156), use release/build.lsrk
for build, the profile and host refusals, build_web, the measurement
choice in publish_web and the two SDK paths in has_macos_sdk. Keep
the provider envelopes and native packaging handles at the boundary.
The release/tests.rs file (30) now replays both cases.

Use shared/step_output.lsrk via release/step.lsrk for the
emit_step_event callback in release.rs (1,156). Pass the original
optional fields to xcli_step_line. The adapter executes the write
and flush operations selected by xcli_step_finish. Use this callback
for both host resolution and stamp events.

The release/sign.lsrk client imports shared/sign_bundle.lsrk.
Use xcli_sign_choice in place of the iOS signer predicate and
xcli_sign_action for the stamp closure in release.rs (1,156).
It uses ast_step from the unchanged apple/stamp source. Keep the
bundle and entitlement paths borrowed as OS strings and feed the
process status or launch error back before returning to stamp.

Import shared/android_staging.lsrk for release.rs (1,156).
release/android.lsrk uses xcli_android_begin, xcli_android_packet
and xcli_android_reply in place of build_android. Keep the OS paths,
child completion and temporary directory in the host until K asks to
publish or terminates. No other group needs to select an APK, choose
builder flags, inspect the package or compute the result digest.

For release.rs (1,156), import shared/builder_stderr.lsrk.
release/stderr.lsrk maps the builder's byte loan to the diagnostic
tail for the terminal step 17. Use xcli_android_stderr in place
of the String::from_utf8_lossy, reverse, take, collect and join
sequence in build_android. Preserve the actual child status.

For release.rs (1,156), import shared/migration_files.lsrk.
release/files.lsrk exposes begin, push and select operations for
the list returned from WorkspacePolicy. Transfer each path into
K at completion of request 3. Request 4 uses the current index to
borrow the K-selected path. Do not retain a Vec of path strings
between the two requests.

## fix

Use shared/fix_file.lsrk and fix/file_name.lsrk for fix.rs and
fix/model.rs (591 lines). Store the original spelling and completed
OS path with xcli_fix_name_store once canonicalization returns.
Use xcli_fix_name_load with that offset when deciding a group and
materializing the borrowed result. The model obtains both record
links from K. The unchanged typed values in the Rust tests remain
legal inputs.

In fix.rs and fix/model.rs (591 lines), import shared/fix_asked.lsrk.
Keep the ordinal suffix from xcli_fix_schedule. Use xcli_asks_get
to borrow the edit while its path is pending and xcli_asks_bind
to add that path to the group input and link it to the request.
The adapter retains the byte loans between calls.

Use shared/fix_item.lsrk for fix.rs and fix/model.rs (591 lines).
xcli_items_index validates the complete item suffix against the
number of bound requests and completed groups. xcli_items_get
resolves the edit link and outcome reference without a Rust
iterator over group bytes. xcli_items_append and xcli_items_commit
also handle projections of typed examples supplied independently
of the file controller.

Use shared/fix_outcome.lsrk for the decision table in fix.rs and
fix/model.rs. Keep the final item suffix and both result loans live
until the last projection. A failed reservation cannot repeat a write.

Pass reason and revision fields through shared/fix_reason.lsrk and
shared/fix_written.lsrk before committing projection offsets. Use the
length-prefixed revision even when its text is empty.

Use shared/fix_rows.lsrk to borrow rows and read counts. Keep the
typed item array live until all returned references expire. The
result bridge uses xcli_fix_value only for the model's JSON domain.

For fix.rs the controller consumes a selector result and the decision
packet. Lend the same immutable packet on every step. Keep the last
cursor for the final item suffix.

The fix input compatibility path uses xcli_fix_normalize on a
previously selected array when xcli_fix_decode returns zero. Keep
the original loan until the reply is complete. For a refusal use
the root ordinal and message from the reply. For success use the
normalized bytes for both the typed reader and scheduling.
