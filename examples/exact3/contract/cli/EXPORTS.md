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

## Frozen records for every group

[shared/shared.lsrk](shared/shared.lsrk) resolves to the original
v1 schema. Vendor its contents as `shared.lsrk` beside the modules
below. The table groups all 149 layouts by the source file's writer.
Every group can import the common layouts. Test groups borrow the
same records as their producers. Keep the original kind numbers,
field order and widths, including IDs for optional values and leases.

| Group | Frozen record names |
| --- | --- |
| common | `CliRange`, `CliStoreRow`, `CliStore`, `CliLease`, `CliResult`, `CliRequest`, `CliCompletion`, `CliSpan`, `CliDiagnosticKey`, `CliChange`, `CliWriter` |
| agent | `CliAgentManifest`, `CliRouteEntry`, `CliShapeEntry`, `CliToolAnnotations`, `CliToolEntry` |
| bake | `CliLayoutFrame`, `CliBakeRunError`, `CliBootOptions`, `CliBakedSession`, `CliBakeFrame`, `CliBakeEval`, `CliTreeBuilder` |
| command | `CliBuiltTs` |
| analysis | `CliAdvised`, `CliCompiledCollection`, `CliPortCompiled`, `CliCheckedDiagnostics`, `CliTermination`, `CliAppTermination`, `CliEntryTermination` |
| session | `CliCachedFileUnit`, `CliFileLoad`, `CliCacheStats`, `CliSessionCache`, `CliCompileCx`, `CliKept`, `CliRetained`, `CliStop`, `CliRetentionState`, `CliCheck`, `CliCompileSession` |
| packages | `CliDeclarationRefusal`, `CliPackageDeclaration`, `CliDeclarationFiles`, `CliEndorsed`, `CliPackageView`, `CliDeclarationError` |
| edits | `CliFixApplicability`, `CliTextReplacement`, `CliFileReplacement`, `CliDiagnosticFix`, `CliCheckDiagnostic`, `CliCheckReport`, `CliCssValue` |
| forma_watch | `CliJob`, `CliChecker`, `CliBase`, `CliWalk` |
| forma_edit | `CliContractOp`, `CliParamLine`, `CliAtRow`, `CliRowRefusal` |
| forma_params | `CliStep`, `CliDesigns`, `CliNames`, `CliAppParams`, `CliShownIndex` |
| vocabulary | `CliRow`, `CliFunction`, `CliTagLine`, `CliHow`, `CliConcept` |
| gallery | `CliCell`, `CliGallery`, `CliInert`, `CliSink` |
| grants | `CliLit` |
| driver | `CliBakeError`, `CliRelatedLocation`, `CliCompileError`, `CliSurfaceFindings` |
| manifest | `CliManifest`, `CliEventStream`, `CliCapturedManifest`, `CliActivity`, `CliAuthManifest`, `CliWebAuth`, `CliWatchEntry`, `CliWidget`, `CliConfiguration`, `CliParameter` |
| locations | `CliSourceMap`, `CliPublicationDeclarations`, `CliDevelopmentLocation`, `CliComponentLocations`, `CliDevelopmentTable` |
| targets | `CliPackageStep`, `CliSavedPackage`, `CliProviderIdentity`, `CliWebProvider`, `CliPreflightDiagnostic`, `CliModuleRequirements`, `CliModuleOperation`, `CliOperation`, `CliPackageRequirements`, `CliInterfaceRequirements`, `CliLegacySetting`, `CliPackageUse`, `CliIssues` |
| native | `CliBound`, `CliNativeSlot`, `CliNativeSelection` |
| paths | `CliOrigin`, `CliResolved`, `CliResolveInputs`, `CliUnreadable`, `CliPackageDesign`, `CliWorkspacePolicy`, `CliActivePolicy`, `CliStaticDataReadError` |
| projection | `CliUseFrame`, `CliUseViews`, `CliEnclosingArm`, `CliResolvedNode` |
| emit | `CliValueCrate`, `CliRustOptions`, `CliTypeNode`, `CliNoted` |
| snapshot | `CliEntry`, `CliEntryDeclaration`, `CliRenderEntry` |
| graph | `CliSources`, `CliImport`, `CliSource`, `CliPackage`, `CliSourceGraph`, `CliGraphBase` |
| imports | `CliEntrySource`, `CliLibrary`, `CliPart`, `CliRefused`, `CliUseLine`, `CliUseFix` |
| symbols | `CliPartialSymbols`, `CliElement`, `CliShadow` |
| profiles | `CliAdmission` |
| assertions | `CliPureAssertScope` |

## Command session

The [command group](command/README.md) exposes the following
boundaries. A command borrows one immutable, NUL-delimited argument
buffer. Each argument index is relative to that buffer. Build options
use offsets relative to the subcommand's argument tail.

| Entry points | Ownership |
|---|---|
| `cli_dispatch`, `cli_main_begin`, `cli_main_request`, `cli_main_complete` | Keep one pending request. Reject a completion with a different session, generation or sequence. Retain the output until its write completes. |
| `cli_build_options`, `cli_build_mode`, `cli_build_begin`, `cli_build_loan`, `cli_build_complete` | The session holds the plan, source map, optional module and warning rows while it stages the plan and all its sidecars. |
| `cli_ts_request`, `cli_ts_advance`, `cli_ts_reply`, `cli_ts_sidecar` | A successful reply gives the three exclusive byte ends in the destination. At a store boundary use the retained string and optional payload IDs in CliBuiltTs. Keep a write error pending through child exit. |
| `cli_report_row`, `cli_report_emit`, `cli_preview_verify`, `cli_graph_json` | Keep output in caller storage. Consume only a completed row or document, including its final newline where required. |
| `cli_verify_begin`, `cli_verify_file`, `cli_verify_sdk`, `cli_verify_exit` | Lend file and SDK names until the job starts. The host resolves paths, executes the selected child job and returns its status. |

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

## Compile context

[context.lsrk](shared/context.lsrk) uses `CliCompileCx` from shared.lsrk.
The producer interns raw and canonical paths by Unix path equality. A
failed canonicalization supplies the key selected by cx.rs, including
the verified missing-leaf fallback. Keep all referenced text live.

| Record or operation | Contract |
| --- | --- |
| `CliOverlay` | Four u32 fields for store, raw path, canonical key and text. |
| `CliDesignOverlay` | Two u32 fields for key and text. |
| `cli_context_empty(store)` | Bind the empty context to a fresh map. All optional fields start absent. |
| `cli_overlay_set(edit overlays, store, raw, key, text)` | One append updates both keys atomically. |
| `cli_held_contract_text(overlays, store, key)` | Last assignment of this spelling in this map, or absent. |
| `cli_contract_text(overlays, cx, key, raw)` | Look up the canonical key, then the authored spelling on a miss. |
| `cli_design_set(edit designs, edit cx, key, text)` | Append a revision and publish its ID in the context. |
| `cli_design_text(designs, cx, key)` | Exact match or absent. A stale revision yields absent. |
| `cli_advance_design_text(edit designs, edit cx, key, text)` | Require an existing matching revision. False leaves the current selection unchanged. |
| `cli_verification_edit(cx, app)` | Test the authored verification entry. |

## Source table

[source_table.lsrk](shared/source_table.lsrk) uses `CliSpan`, `CliRange`,
`CliRelatedLocation` and `CliCompileError` from shared.lsrk. The loader
zips source columns in load order. All fields are u32 IDs.

| Record or operation | Contract |
| --- | --- |
| `CliSourceUnit` | Path, origin, optional home, digest and source text. |
| `CliSourceTable` | First row and number of rows. IDs are relative to the table. |
| `cli_source_table(units)` | Start a new table after existing units. |
| `cli_source_append(edit units, edit table, unit)` | Append one complete unit to the active suffix. |
| `cli_source_find(units, table, path)` | Return the first local source ID or absent. |
| `cli_source_unit(units, table, id)` | Read a valid source ID, including its home and digest. |
| `cli_source_relocate(edit units, table, paths)` | Commit a validated replacement list atomically. The caller must supply the ordered prefix matches. |
| `cli_source_resolve(units, table, spans, lists, edit related, edit error)` | Replace the primary file and fill absent related files by span. Refuse an invalid handle before editing. |

An error's related ID selects a half-open range in the related-location
arena. Never overlap the mutable region with another live error's list.

## Session entry and return

Use [session_state.lsrk](shared/session_state.lsrk), context.lsrk and
shared.lsrk. The session, compile context and active and configured
policy records retain their original v1 layouts. A compilation holds
the session exclusively from enter to leave.

| Operation | Contract |
| --- | --- |
| `cli_session_new(store, cache)` | Bind an unused overlay map and session cache. |
| `cli_session_policy(edit session, policy)` | Swap an optional workspace policy ID, returning its previous ID. |
| `cli_session_contract(edit overlays, session, raw, key, text)` | Set both spellings in the session's current map. |
| `cli_session_clear(edit session, fresh)` | Replace all Contract overlays with a fresh map and return the old ID. |
| `cli_session_design(edit designs, edit session, key, text)` | Set a revision or clear with two absent IDs. |
| `cli_session_enter(session, policies, edit active, edit cx)` | Install a fresh compile context and active policy with zero bytes charged. Fail without changing the prior context. |
| `cli_session_leave(edit session, cx)` | Verify borrowed IDs and carry back the design revision after a normal return, including a refusal. |

## Source graph

[source_graph.lsrk](shared/source_graph.lsrk) uses the frozen
`CliSourceGraph`, `CliSource`, `CliPackage`, `CliCompileError`
and `CliRange`. Pass separate arenas. On allocation failure abandon
the unpublished graph. Previously published ranges remain unchanged.

| Record or operation | Contract |
| --- | --- |
| `CliGraphStart` | Five u32 offsets into sources, packages, consulted paths, errors and owners, in that order. |
| `cli_graph_begin` | Snapshot the five lengths before loading the root. |
| `cli_graph_find` | First position of a path relative to a sealed source range, or absent. |
| `cli_graph_owner` | Append only the first package for each root, before checking if the asset exists. |
| `cli_graph_icon` | Add an existing permitted asset to sources and every other candidate to consulted paths. |
| `cli_graph_manifests` | Append missing owner manifests after the other consultations. Preserve existing duplicates. |
| `cli_graph_seal` | Append five half-open ranges, then publish their IDs in a single graph root. Partial loads retain errors and prior inputs. |

## Absolute view frames

[layout_frames.lsrk](shared/layout_frames.lsrk) imports `CliLayoutFrame`
from shared.lsrk. `CliViewFrame` holds a u32 view and its nested frame.
Each component of a frame is a u32 carrying the exact f32 bits.

| Operation | Contract |
| --- | --- |
| `cli_layout_child` | Add relative f32 offsets to the parent origin. The child supplies its own width and height. |
| `cli_view_frame_set` | Replace an existing view's frame or append a new row. |
| `cli_view_frame_find` | Return the row index or the absent sentinel. |
| `cli_view_frame_at` | Read a valid row by index. |
| `cli_view_frame_get` | Look up a view ID, defaulting to a zero box. |
| `cli_view_frame_clear` | Clear the projection and return the previous view count. |

## Bake evaluation

[bake_eval.lsrk](shared/bake_eval.lsrk) uses `CliResult` from shared.lsrk.
The VM owns the code and values. The evaluation owns two ordered arenas
of u32 fields and pins the referenced objects for the entire evaluation.

| Record or operation | Contract |
| --- | --- |
| `CliBakeResource` | Optional value, optional failure triple, pending and current flags. |
| `CliBakeDerive` | Optional component owner, optional step sequence, optional cached value. |
| `cli_bake_resource_empty`, `cli_bake_resource_at` | Missing reads yield absent value and failure, with both flags clear. |
| `cli_bake_resource_put` | Replace one resource or append at the next index. Reject gaps. |
| `cli_bake_derive_add` | Append one derive without a cache entry. |
| `cli_bake_derive_request` | After component-property lookup, return cached value (0), malformed (1), required steps (4), or depth exhaustion (7). |
| `cli_bake_derive_save` | Save a successful evaluation only for an unowned derive. |
| `cli_bake_derive_reset` | Drop cached answers and report their count. |

## Bake frame stack

[bake_frames.lsrk](shared/bake_frames.lsrk) uses the frozen
`CliBakeFrame` sum (kind 10) and u64 payload cells in schema order.
Use separate u32 map IDs for slots, argument code and values.
Only read prefixes of a stack built by the functions below.

| Record or operation | Contract |
| --- | --- |
| `CliBakeBinding` | Store, key and leased value ID, all u32. |
| `CliComponentArgument` | Frame position, code ID and optional value ID, all u32. |
| `cli_binding_set`, `cli_binding_get` | Insert or update a map entry. Missing reads return the absent ID. |
| `cli_bake_push`, `cli_bake_pop` | Validate a frame's tag, arity and payload widths and update both stack arenas together. |
| `cli_bake_owner_slot` | Read the nearest slot in a live frame prefix. |
| `cli_bake_component_arg` | Find the innermost matching component argument. Use its position as the argument evaluation prefix. |
| `cli_bake_cut` | Resolve region depth, or total depth for an absent region. Refuse depths above 65535. |

## Tree builder

[tree_builder.lsrk](shared/tree_builder.lsrk) uses the frozen
`CliTreeBuilder`, `CliBakedSession` and the view-frame store. Pass fresh
IDs for the pending projection's lists. Keep the prior tree live
until the kernel accepts the entire operation list.

| Operation | Contract |
| --- | --- |
| `cli_builder_begin` | Bind the plan, evaluator and output tables. Start view IDs at one. |
| `cli_builder_alloc` | Allocate the next view ID. Return zero on exhaustion. |
| `cli_builder_root` | Append a previously allocated view in root order. |
| `cli_builder_publish` | Commit the accepted tree, roots, sites and journal, retiring frames. Reject stale plan or evaluator IDs. |

## View sites

Use [view_sites.lsrk](shared/view_sites.lsrk) alongside tree_builder.lsrk.
The site table has one `CliViewSite` per view with one u32 node ID.

| Operation | Contract |
| --- | --- |
| `cli_view_site_add` | Allocate a view and its site together. Return zero without advancing the builder on failure. |
| `cli_view_site_get` | Return the node for a one-based view or the absent sentinel. |

## Pure assertion scope

[pure_scope.lsrk](shared/pure_scope.lsrk) uses `CliPureAssertScope`
and `CliResult`. The two predicates are named operations selected by the
caller. Code, value and plan IDs refer to the original owner's tables.

| Operation | Contract |
| --- | --- |
| `cli_pure_new` | Bind a plan and fresh derive cache. |
| `cli_pure_slot` | Admit only exact locale and format slot names. Status 4 asks for execution of the returned code in a new scope. |
| `cli_pure_derive` | Return a cache hit before consulting the plan. On a miss admit only the data prefix. Run the returned code in the current scope. Malformed results carry the original program counter. |

## Compiler callback dispatch

[compile_call.lsrk](shared/compile_call.lsrk) defines `CliCompileCall`.
Its four u32s are kind, path, source and stage. The next four booleans
are mapped, surfaces, warned and first. The last three u32s are plan,
map and errors. The source slot holds the file ID after parsing text.
`CliRankedWarning` contains a frozen CliCompileError and a u32 rank.

| Operation | Contract |
| --- | --- |
| `cli_compile_begin` | Select text (0), path (1), supplied file text (2), all path errors (3), all supplied file errors (4), warned path (5) or warned build with surfaces (6). Missing inputs yield stage 2. |
| `cli_compile_resume` | Supply the exact pending stage and its value, optional map and error count. A stale stage or incomplete successful payload is rejected without advancing. Stage 0 publishes the plan, stage 1 publishes the first or all errors. |
| `cli_compile_warnings` | Stable rank sort the call's suffix after success or refusal. Drop that suffix when syntax is incomplete or the caller requested no warnings. |

Stage 10 requests a read. Stage 11 calls the path lowering provider with
the mapped, surfaces and warned flags and consumes its joined result.
Text stages 12 through 19 request parse, resolve_clock_timelines,
params, vars, check_text_data_decls, unresolved-use checking,
check_text_profile and compile_file_output, respectively. Return the
parser's file ID at stage 12 and edit that file through the later
passes. All row IDs must remain on this call's lease. Stage numbers
are internal to this turn and distinct from session request codes.
The callback dispatch does not implement its producers.

## Retained checks

[retention.lsrk](shared/retention.lsrk) uses the frozen `CliKept`,
`CliRetentionState` and `CliRetained` records. Intern the cleared file,
strings and expansion by equality. The type witness must use the
checker's debug representation, as the Rust comparison does.

| Operation | Contract |
| --- | --- |
| `cli_retention_begin` | Initialize a checked offer with fresh path and lowering captures. |
| `cli_retention_try` | Consume a matching offer only if all designs parsed. Keep a declined offer for the next check. |
| `cli_retention_save`, `cli_retention_paths` | Keep new checked data and path IDs when requested. |
| `cli_retention_verify`, `cli_retention_refused` | Mark stale on disagreement or fresh refusal. Clear an offered scan on disagreement. |
| `cli_retention_return` | Choose the next offer after a write check. |
| `cli_retention_publish` | Materialize the retained build result, including paths, lowering rows and credit. |

## Source maps

[source_map.lsrk](shared/source_map.lsrk) uses the frozen `CliSourceMap`
and a `CliNameSource` pair of u32 generated and authored span IDs.

| Operation | Contract |
| --- | --- |
| `cli_map_commands` | Substitute authored command spans once in the private suffix. Leave absent spans unchanged. |
| `cli_map_create` | Append a map. Keep a snapshot for a nonempty widgets, live_activities or watch member, including a non-array. Encode a missing or empty array as zero and a non-array as the u32 maximum. |
| `cli_map_find` | Find the first map for sites and graph base. |
| `cli_map_relocate` | Replace only the named map's source table after a successful relocation on the expected original. |

## Active workspace policy

[active_policy.lsrk](shared/active_policy.lsrk) uses `CliWorkspacePolicy`
and `CliActivePolicy` from shared.lsrk. `CliReadAllowance` holds u32
index and root, u64 used and limit, and a pending flag.

| Operation | Contract |
| --- | --- |
| `cli_policy_activate` | Append a fresh policy with zero usage and return its index. |
| `cli_policy_remaining` | Return the remaining aggregate byte allowance, saturating at zero. |
| `cli_policy_request` | Resolve pinned and static-data root selection. Compute the cap before the handle-relative read. |
| `cli_policy_charge` | Settle once on the same live policy. Reject stale, unsuccessful or over-budget replies. Charge before checking text encoding. |

## App parameter tables

[app_params.lsrk](shared/app_params.lsrk) defines `CliAppParamEntry`
with u32 path, `CliAppParams` params and `CliShownIndex` shown in order.

| Operation | Contract |
| --- | --- |
| `cli_app_params_set`, `cli_app_params_find` | Insert or replace by path. Distinguish loaded, missing, unreadable and loader refusal (0 through 3). Keep the known package roots on a loader refusal. A replacement invalidates the shown index. |
| `cli_app_shown` | Probe with the absent sentinel, fill once with the lowerer's completed index and refuse stale token-list IDs. |
| `cli_app_library_member` | Include components with parts or a named identity in the app library. |

Reserve the same empty-list ID in each provider's table. The indexed
token spelling operations remain in vendor/contract/lower/params/shown.lsrk.

## Lean emitter

[lean_emitter.lsrk](shared/lean_emitter.lsrk) defines
`CliLeanEmitter` with u32 checked, root, first and count, bool queried,
u32 records and bool format_used. `CliFormatRecord` pairs u32 locale and
value IDs.

| Operation | Contract |
| --- | --- |
| `cli_lean_begin`, `cli_lean_append` | Own an output suffix for a checked document and its expanded root. Roll back each short append in full. |
| `cli_lean_locales`, `cli_lean_format_find` | Order the base locale first and look up a format by locale. |
| `cli_lean_formatter` | Cache the first localized records answer including absence. Tell the expression emitter when to read the format slot. |

## Assertion derive cache

[pure_cache.lsrk](shared/pure_cache.lsrk) uses the pure scope and
`CliPureMemo`, four u32 IDs for plan, cache, index and value.

| Operation | Contract |
| --- | --- |
| `cli_pure_cached` | Read a cached lease by scope and derive index. |
| `cli_pure_probe` | Return the hit or the code request from the pure scope. |
| `cli_pure_complete` | Publish only a successful run. Never admit an absent value. |

## Publication declarations

[declarations.lsrk](shared/declarations.lsrk) uses the frozen
`CliSourceMap` and `CliPublicationDeclarations`. `CliDeclarationTurn`
holds u32 stage, plan, snapshot, exports, bool secondary, local and
u32 widget, result. An empty export list still counts as present.

| Operation | Contract |
| --- | --- |
| `cli_declarations_begin` | Select omission (0), widget plan admission (1) or TypeScript generation (2). |
| `cli_declarations_admit` | Select the admitted widget plan when present. Reject an unsuccessful admission at stage 3. |
| `cli_declarations_publish` | Set the replay flag for design exports or a widget plan. A short store leaves the turn retryable. |
| `cli_declarations_get` | Read a committed declaration's text ID at stage 4, otherwise return the absent ID. |

## Bake requests

Use [bake_scope.lsrk](shared/bake_scope.lsrk) with bake_eval and
bake_frames. `CliBakeQuery` holds u32 tag and index, u64 pc and u32
requested depth. `CliBakeReply` holds u32 status, value and live
prefix, plus the same u64 pc. The operation tag travels with the
request and is matched in K.

`cli_bake_dispatch` accepts slot (0), derive (1) or explicit property
(2). It returns a leased value (0), malformed (1), absent property
(2), argument code and caller prefix (4), derive steps (5) or call
depth failure (7). Keep the caller’s frame stack and code leases
until the evaluation returns.

## Baked sessions

Import `CliBakedSession` from shared.lsrk and the operations below from
[baked_session.lsrk](shared/baked_session.lsrk). `CliBakeRefresh` holds
five u32 fields in order, plan, eval, next, count and status. Status 4
is in progress, 1 failed, 0 finished.

| Operation | Contract |
| --- | --- |
| `cli_baked_add`, `cli_baked_find` | Store the session or find its first row by plan and evaluator. |
| `cli_baked_set` | Apply an already constructed viewport (0), a finite epoch and offset (1), or a positive finite narrowed font size (2). Floating inputs use f64 bits. |
| `cli_refresh_begin`, `cli_refresh_fact`, `cli_refresh_finish` | Visit resources in order, writing each supplied fact into both tables. An absent value leaves that row in place. Failure retains earlier writes. Only a successful finish resets cached derives. |

## Pure scenarios

[scenario.lsrk](shared/scenario.lsrk) defines `CliPureScenario` with
u32 plan, phase, next and `CliScenarioCell` with u32 name, owner, code,
value, staged and bool allowed. Use one pair of slot and derive arenas
per scenario. The absent sentinel marks no owner or no code.

| Operation | Contract |
| --- | --- |
| `cli_scenario_new`, `cli_scenario_add` | Begin in boot phase 3. Seed each slot with Unit or its validated initializer and derivatives with absent values. |
| `cli_scenario_find` | Return the first matching committed root value. |
| `cli_scenario_action` | From idle (0) validate arity, argument conformance and write IDs. Start writes (1) against a copy of the slot values. |
| `cli_scenario_recompute`, `cli_scenario_next`, `cli_scenario_derived` | Refuse a trapped or ill-typed action. In phase 2 recompute unowned lowered derives in order. A failure leaves prior committed values visible. |
| `cli_scenario_publish` | Commit both tables once the entire derive pass is complete and return to idle. |

## Scenario callbacks

[scenario_scope.lsrk](shared/scenario_scope.lsrk) uses scenario.lsrk.
`CliPureQuery` holds u32 tag, index, value and u64 pc.
`CliPureAnswer` holds u32 status, index, value and u64 pc.

`cli_scenario_dispatch` selects slot (0), derive (1), executable (2),
cut (3), param (4) or store (5). A missing region uses the absent ID.
A successful store changes only the staged value. Answers preserve the
queried index and wide fault location. Status 0 succeeds, 1 reports
malformed, 2 absence, 3 bad parameter and 4 an undeclared write.

## Development site storage

[development.lsrk](shared/development.lsrk) uses `CliDevelopmentTable`,
`CliDevelopmentLocation` and `CliDevelopmentEntry` (u8 kind, u64 id and
location). Keep the verified XST bytes live for all three offsets.

| Operation | Contract |
| --- | --- |
| `cli_development_begin` | Bind the plan digest and optional revision to a fresh suffix. The entries field holds the suffix start. |
| `cli_development_add` | Append one verified location in strictly increasing (kind, id) order. Duplicate, descending and unknown keys fail before insertion. |
| `cli_development_find` | Binary search the table up to its captured exclusive end, preserving all 64 bits of the ID. |

## Contract overlay replacement

[overlays.lsrk](shared/overlays.lsrk) uses `CliOverlay` from context.lsrk
and the frozen `CliCompileSession`. `CliOverlayInput` contains raw path,
canonical key and text IDs, all u32.

| Operation | Contract |
| --- | --- |
| `cli_overlays_present` | Check whether a store has any installed rows. |
| `cli_overlays_replace` | Install all path aliases in order on a fresh store. A refused input or a short arena rolls back the suffix and leaves the current store in place. |
| `cli_overlays_contains` | Probe an optional missing-file key without dereferencing an absent store or key. |

## Forma Contract operations

[contract_op.lsrk](shared/contract_op.lsrk) uses the frozen
`CliContractOp` and `CliParamLine` and a `CliEditTarget` consisting of
a component flag and u32 name. The absent name denotes invalid input.

| Operation | Contract |
| --- | --- |
| `cli_contract_store` | Append one operation and its ID payload in the frozen tag and field order. Roll back both loans on failure. |
| `cli_contract_field` | Resolve a field through the u64 payload table after checking the arity, range and ID width. |
| `cli_contract_declared` | Select a style or component target. A located row uses the empty style. AddParam uses the parameter line's component. |

## Lean list callbacks

[lean_list.lsrk](shared/lean_list.lsrk) uses `CliLeanEmitter` from
lean_emitter.lsrk. `CliLeanList` contains u32 kind, first, count, next,
failure and bool closed.

| Operation | Contract |
| --- | --- |
| `cli_list_begin` | Select expression (0), statement (1) or node (2) writer. Retain the output mark. |
| `cli_list_request` | Request expr (1), stmt (2), node (3) or closing bracket (4). Zero rejects invalid or finished turns. |
| `cli_list_supply` | Append one writer result or close the list. Reject stale replies. On failure roll back the entire list, preserving any earlier output and the first diagnostic ID. |

## Provenance

[provenance.lsrk](shared/provenance.lsrk) uses source_table.lsrk,
paths/workspace_policy.lsrk and vendor/base/text.lsrk as siblings.
`CliProvenanceCtx` holds a root path ID and a CliSourceTable.
`CliProvenanceLocation` contains u32 path, line, col and end_col.

| Operation | Contract |
| --- | --- |
| `cli_provenance_begin` | Bind an app root and source table on one lease. |
| `cli_provenance_attach` | Resolve span.source_id if present. Always preserve line and both columns. |
| `cli_provenance_name` | Strip the app root by path component, convert invalid UTF-8 lossily and return the byte count or -1 for a short destination. |

## Injection links

[injectors.lsrk](shared/injectors.lsrk) uses `CliComponentLink` (u32 key,
component and next) and `CliLinkBucket` (u32 first, last and count).
Intern equal spellings to the same dense ID in both maps. Keep their
buckets and links separate.

| Operation | Contract |
| --- | --- |
| `cli_link_key` | Add an empty bucket for the next spelling. |
| `cli_link_bind` | Append a component to the named bucket, preserving declaration order and duplicates. |
| `cli_link_first` | Return the first link or the absent sentinel. |
| `cli_injected_by` | Validate the chain and write the component prefix. Return the number of matches, -1 for a short loan or -2 for inconsistent links. |

## Provider queries

[providers.lsrk](shared/providers.lsrk) uses the separate provider
buckets and links described above. `CliProviderCursor` is three u32s,
key, link and left.

| Operation | Contract |
| --- | --- |
| `cli_provide` | Index a component's list of provided names. Discard the unpublished index after an allocation failure. |
| `cli_provided_by` | Begin a query with an independent cursor. Missing keys have zero results. |
| `cli_provider_next` | Return the next component, or the absent sentinel on exhaustion or an inconsistent link. |

## Located row edits

[at_rows.lsrk](shared/at_rows.lsrk) uses the frozen `CliAtRow` and
`CliResult`. Intern equal digests to the same u32 ID.

| Operation | Contract |
| --- | --- |
| `cli_at_row_add`, `cli_at_row_find` | Append a row and find a coordinate in an exclusive prefix. |
| `cli_at_row_order` | Check all digests, then duplicate places, before writing the reverse line and column permutation. Status 6 marks stale, 1 duplicate and 2 a short destination. On refusal value indexes the offending row. |

## Workspace configuration

[policy_config.lsrk](shared/policy_config.lsrk) uses the frozen
`CliWorkspacePolicy` and vendor/base/text.lsrk. `CliPolicySetup` has
a policy and two u32s, stage and index.

| Operation | Contract |
| --- | --- |
| `cli_policy_begin`, `cli_policy_canonical` | Request canonicalization (1) and bind the resolved root for metadata (2). |
| `cli_policy_directory`, `cli_policy_opened` | Require an existing directory and UTF-8 path before open (3). Publish (0) only after Directory accepts the canonical root. Stages 4, 5 and 6 mark IO, kind and encoding failure. |
| `cli_policy_find` | Match the root and both full-width byte limits. |

## Parameter lines

[param_lines.lsrk](shared/param_lines.lsrk) uses the frozen
`CliParamLine` and two u32 pairs, `CliParamAttribute` (key, value)
and `CliParamAttributes` (first, count).

| Operation | Contract |
| --- | --- |
| `cli_param_word` | Require an ASCII letter or underscore first, then letters, digits, underscores or hyphens. |
| `cli_attributes_new`, `cli_attribute_insert` | Build a new suffix in syntax ATTRIBUTES order. Reject unknown, absent and duplicate fields. Supply the syntax ordinal and the Contract literal ID. |
| `cli_param_line_add`, `cli_param_line_find` | Check the supplied name and kind spellings before storing, then search by component and name IDs. |

## Calls with a session context

[with_context.lsrk](shared/with_context.lsrk) defines `CliSessionCall`
with CliRequest request, CliCompileCx context, u32 active_first and
bool open. Stage session_callbacks.lsrk with shared/oracle/stage_session.py
to import the session owner's request and resume bodies unchanged.

| Operation | Contract |
| --- | --- |
| `cli_call_new`, `cli_call_open` | Bind one session request in the 21–34 range to a fresh context. Keep the optional active policy until the final result. |
| `cli_call_resume` | Validate a reply through the session owner's cli_session_resume. Keep tail requests live. Publish the design overlay after success or refusal, discard it on cancellation and release only this call's active policy. |

## Resolver inputs

[resolve_inputs.lsrk](shared/resolve_inputs.lsrk) uses the frozen
`CliResolveInputs` with the active policy and overlay stores.

| Operation | Contract |
| --- | --- |
| `cli_resolve_open`, `cli_resolve_borrow` | Select session or plain inputs and validate a replacement policy index. |
| `cli_resolve_probe` | Ask for a missing-file key only for an app's Contract file when overlays exist. Supply the final filename. |
| `cli_resolve_held` | Check workspace containment on the canonical key and membership of the overlay map. Supply root and path bytes from their pinned IDs. |

## Missing file keys

[missing_key.lsrk](shared/missing_key.lsrk) uses the session owner's
cx_keys.lsrk with sibling imports supplied by shared/oracle/stage_session.py.
`cli_missing` converts the paths group's cursor to that producer's
absent-leaf operation. Requests 1, 2 and 3 ask for symlink metadata,
canonical parent and directory status. Keep the parent reply during
the final check. Return 4 for a joined key, 0 for no key, -1 for a
short loan and -2 for invalid state.

## Manifest tools

[manifest_tools.lsrk](shared/manifest_tools.lsrk) uses the frozen
`CliToolEntry` and `CliToolBatch` with u32 first and count.

| Operation | Contract |
| --- | --- |
| `cli_tools_begin`, `cli_tools_add`, `cli_tools_find` | Own an ordered tool suffix and find the first row for a name handle. |
| `cli_tools_stage`, `cli_tools_commit` | Copy the five transport words for the pending append. Validate both cursors, the tools array and the next ordinal. Publish all five words together on success and preserve the original on error. |

## Tool payloads

[tool_entry.lsrk](shared/tool_entry.lsrk) imports manifest_tools.lsrk.
`cli_tool_extract` validates the boundaries and boolean tags of the
agent writer's fifteen-child tuple. It then appends one frozen
`CliToolEntry` with field offsets into the immutable six-word tree,
direct booleans and an absent ID for a null face digest. This internal
consumer assumes the agent writer produced the typed value tree.

## Cache payload slots

[cache_tables.lsrk](shared/cache_tables.lsrk) uses the frozen
`CliSessionCache` and `CliCachedFileUnit`. `CliCacheValue` has u32
value and summary. The absent sentinel marks a free slot or an unused
summary. An entry holds a lease on the supplying owner's arena.

| Operation | Contract |
| --- | --- |
| `cli_cache_owner` | Bind the files, designs, data and stats loans at tick zero. |
| `cli_cache_file`, `cli_cache_handle` | Create the paired file and summary payload or the single design or text handle. |
| `cli_cache_reserve` | Grow one private payload arena to 1,024 slots and, for files, 1,024 spill slots as well. Retry before using the lookup table on failure. |
| `cli_cache_find` | Read a slot or the absent sentinel. |
| `cli_cache_apply` | Install a fresh or promoted payload at the session owner's transfer destination, spilling or releasing the prior lease. Take the new tick from stats word six. |
| `cli_cache_release` | Drop every payload reference on clear and return the reserved slot count. Stats and tick survive. |

## TypeScript table lookup

[ts_nodes.lsrk](shared/ts_nodes.lsrk) uses `CliTsType` (u32 kind,
elem, first, count, name, alias and bool present) and `CliTsNode`
(u32 kind, elem, first, count, name and bool anonymous).
Use the absent sentinel for missing references. Names and fields
borrow the type owner's immutable tables.

| Operation | Contract |
| --- | --- |
| `cli_ts_plan_node` | Select number, bool, string, unit, option, list or record (0 through 6) from a Plan loan. |
| `cli_ts_checked_node` | The checked input also admits numeric ID, string ID, enum and tagged enum (7 through 10). Resolve aliases and mark anonymous fields. |
| `cli_ts_note`, `cli_ts_lookup` | Append nodes in order or fulfill a pending ID once. Output tag 7 defers, 8 refuses. |

## bake_memo.lsrk

`CliBakeMemo` is a pair of table and value-list row IDs created by
`cli_memo_pair`. The table has a selected handle and live count (two
little-endian words), then one word per derive. Lend its exact extent.
`cli_memo_reset` initializes the table with the bake group's cli_bake_memo
and clears the list. `cli_memo_find` returns the leased Value ID or
0xffffffff. `cli_memo_save` retains one Value per assigned handle and
updates existing slots in place. A refused write leaves both loans
unchanged. Stage the bake group via shared/oracle/stage_bake.py.

## bake_catalog.lsrk

`CliCatalogSession` replaces the four flag handles in the original
BakedSession with one catalog ID. `cli_catalog_session` preserves the
other handles and settings. `cli_catalog_find` selects by Plan and
evaluator. `cli_catalog_publish` writes operation zero to a fresh loan
and publishes its ID only after success. Return values are a byte
count, -1 for capacity and -2 for invalid input. Use `cli_catalog_flags`
on the published prefix for the placeholder, store, entropy and pending
bits from low to high. An absent row returns 0xffffffff.

## builder_ops.lsrk

`CliStyleBatch` owns the first operation, count and child-pool length
in an arena of the kernel's `KsStyleOp`. Use `cli_ops_begin` then
`cli_ops_push` for contiguous writes. `cli_ops_last` returns the last
matching arena position or 0xffffffff. `cli_ops_write` returns the
number of u32s encoded by the owner's ks_style_op_set, -1 for a short
output or -2 for invalid tags. The unchanged consumer module in
shared/oracle/providers/style_tree.lsrk was generated at e8e8008207 by
running `python3 -B shared/vendor.py DEST tree` under kernel/style.
Stage it as style_tree.lsrk alongside this file.

## Contract history reads

[history_read.lsrk](shared/history_read.lsrk) uses `CliHistoryKey`
(u32 style, state and row), `CliHistoryItem` (key, u32 literal, bool
spread and border) and `CliHistoryRead` (u32 first, count and rest).
Intern keys and typed literal values across both files. Use state zero
for style rows, the absent sentinel for a spread-only key and the same
numeric ID for equal positive and negative zero.

| Operation | Contract |
| --- | --- |
| `cli_history_read`, `cli_history_note` | Begin a file at the arena tail and append in source order. Rest names the non-row text. |
| `cli_history_same`, `cli_history_find` | Compare complete keys and return the first literal or first spread position independently. |

## State edits

[history_edits.lsrk](shared/history_edits.lsrk) uses `CliStateEdit`
(history key, u32 before and after, bool order). Before and after are
typed literal IDs. The absent sentinel marks insertion or deletion.

| Operation | Contract |
| --- | --- |
| `cli_state_edits` | Compare first occurrences in before-then-after order. Restore the prior arena length on refusal. |
| `cli_state_order` | Append one changed common-border sequence per state block. Refuse duplicates. |
| `cli_state_find` | Look up a key and order bit in the current edit suffix. |

## Retained payload moves

[kept_rows.lsrk](shared/kept_rows.lsrk) imports retention.lsrk.
`CliKeptCapture` has u32 types, expanded and scan handles.
`cli_kept_capture` binds them. `cli_kept_save` publishes a frozen
`CliKept` and consumes the optional scan only on successful capture.
`cli_kept_reuse` returns the three handles on a match and three absent
sentinels on refusal. The retention state retains an unmatched offer.

Use `cli_kept_checked` to fill a capture from the owners' document
and checked file in the same generation. It uses cs_file_read and
ct_checked_find to exclude syntax errors, stale or refused checks and
foreign roots. Import vendor/contract/syntax/shared/document.lsrk and
vendor/contract/types/shared/checked.lsrk unchanged as siblings.

## CSS import admission

[css_admission.lsrk](shared/css_admission.lsrk) uses `CliCssAdmission`
(u32 text, svgs, app, path and op). `cli_css_admit` selects file
inspection (0) or standalone admission (1). `cli_css_file` supplies
the file result once. `cli_css_dispatch` accepts a fresh session and
returns 1 for standalone, 2 for an app build and 0 on refusal. Only
the build installs a nonempty overlay. `cli_css_finish` consumes the
outstanding reply.
Operation 5 rejects a missing text or SVG handle before any filesystem request.

## Publication artifacts

[artifacts.lsrk](shared/artifacts.lsrk) uses `CliArtifact` (u32 path,
bool had_file and replace, u32 optional slot). `cli_artifact_add`
checks canonical identity and the publishing owner's slot spelling
before append. Intern paths by byte equality. `cli_artifact_find`
selects the first path. `cli_artifact_metadata` changes the prior-file
bit at a valid index. `cli_artifact_flags` supplies journal and
recovery bits 1, 2 and 4 in field order.

## Publication slots

[publication_slots.lsrk](shared/publication_slots.lsrk) uses
`CliPublicationSlot` (u32 path, parent, directory and bool live)
and `CliSlotPath` (u32 base and name, bool beside).
`cli_slot_path` selects a numeric stage child or a sibling name.
`cli_slot_open` appends a live pair or a missing slot. It refuses
partial pairs and duplicate live paths. `cli_slot_find` locates a
live pair. `cli_slot_take` transfers it once for cleanup. The
filesystem owner supplies all directory handles.

## Publication transactions

[transaction.lsrk](shared/transaction.lsrk) uses `CliTransaction`
(u32 stage, session, generation, outputs, sequence, op and index,
bool committed, recovery_failed and done). `cli_transaction_begin`
binds the stage path and a private 12-word cursor. Count all outputs
including any plan. `cli_transaction_step` projects the current
journal to operation flags and serves the publish owner's nine-word
protocol. Return 4 requests work, 2 needs storage or missing journal
rows, 6 rejects stale input. Terminal status retains the commit and
recovery outcomes independently.

## Forma source traversal

[import_sources.lsrk](shared/import_sources.lsrk) uses
`CliImportWalk` (u32 root, path and op) and `CliImportSource`
(u32 name and text). `cli_import_begin` selects a directory or single
file. `cli_import_entry` accepts a listing entry or the absent path
at end of directory. Operations 0 through 4 mean done, list,
read, overflow and next entry. `cli_import_supply` commits one
completed file. `cli_import_find` selects the first matching name.
Retire both arenas on error.

## Web source locations, symbols and checker facts

For web's `contract-session` entry, vendor the following files with
their original basenames. Start with [shared.lsrk](shared.lsrk).
The six consumer rows account for 2,281 lines.

| Operation | Files from contract/cli | Use |
| --- | --- | --- |
| CompileSession | [session_state.lsrk](shared/session_state.lsrk), [context.lsrk](shared/context.lsrk) | `cli_session_new`, `cli_session_contract`, `cli_session_enter` and `cli_session_leave` bind the overlays and cache. Use one fresh context per invocation. |
| SourceMap | [source_map.lsrk](shared/source_map.lsrk), [source_table.lsrk](shared/source_table.lsrk) | `cli_map_create` binds `CliSourceMap.sources` to an index in the arena of `CliSourceTable`. Use `cli_source_unit` in local ID order for the captured paths and texts. |
| Symbol graph | [source_symbols.lsrk](shared/source_symbols.lsrk) and the types owner's [checked.lsrk](../types/shared/checked.lsrk) | Store one definition arena and one edge arena per compilation. Keep the sealed checker generation and source loans live through the last lookup. |
| Publication declarations | [declarations.lsrk](shared/declarations.lsrk) | `cli_declarations_begin` with local true and secondary false, then `cli_declarations_admit` for a snapshot request and `cli_declarations_publish` after the TypeScript producer replies. The selected plan is turn.plan. |

All new fields are u32. `CliSourceLocation` contains file, line, col
and end_col. `cli_source_location` resolves a `CliSpan` index through
the selected source table, including its nonzero base. A missing file
ID distinguishes a bad lookup from a valid zero coordinate.
`CliSymbolDefinition` holds kind, name, span, optional checked type ID
and optional writes list. `cli_symbol_define` returns the next definition
index. `cli_symbol_checked` attaches a sealed type fact for a declaration's
occurrence and scope. No type is attached on a stale or missing fact.

`CliSymbolEdge` contains the reference span and its target index.
`cli_symbol_refer` suppresses hidden and self references. Intern equal
spans together. `cli_symbol_target` selects the last matching edge of
the supplied kind at file, line and column. For binding-stops pass the
interned fn kind, then resolve the returned definition's span through
`cli_source_location`. The two arenas replace the JSON round trip for
this lookup. The symbol resolver supplies the already resolved edges.
See [source_symbols_test.lsrk](shared/source_symbols_test.lsrk).

The checker and lowering owners publish their own records. Use the
original [checker exports](../types/EXPORTS.md) and
[lowering exports](../lower/EXPORTS.md) for those producers. The
settlement builder belongs to [exact-plan](../../plan/EXPORTS.md).

## Terminal contract result for host/tui-stub

For `compile_path_terminal`, vendor [shared.lsrk](shared.lsrk),
[terminal_compile.lsrk](shared/terminal_compile.lsrk), and exact-plan's
[records.lsrk](../../plan/shared/records.lsrk) and
[plan.lsrk](../../plan/shared/plan.lsrk) unchanged. The two callers
are supervisor.rs and bin/exact_tui_build.rs (1,889 lines).

`CliTerminalCompile` has u32 fields path, stage, source, root, file,
sources, plan, start and count. Start with `cli_terminal_begin(path)`.
Pass each requested stage and its answer to `cli_terminal_resume` with
the start of the new suffix of `CliCompileError` rows. The suffix must
remain live until consumed. An out-of-order reply leaves the turn
unchanged. The stage numbers and payloads are fixed.

| Stage | Operation and result |
| --- | --- |
| 1 | Read the entry and return its text ID. |
| 2 | Resolve the app root and return its path ID. |
| 3 | Load the file and source table. Return both IDs. |
| 4 | Run the terminal profile check first. Resolve every refusal through the loaded sources with `cli_source_resolve` from [source_table.lsrk](shared/source_table.lsrk). A success has no payload. |
| 5 | Run checked compilation with the terminal profile and the original source. Supply the index of the resulting typed Plan view. |
| 6 | Call `cli_terminal_emit` with that view arena and its exact-plan loans. It uses `plan_save` to append canonical bytes. Keep the loans alive while the host uses the plan. |
| 7 | Consume `views.at(turn.plan)` and the payload at `dst.as_slice().tail(turn.start).take(turn.count)`. No second encoding is needed. |
| 8 | Iterate indices from zero up to count, exclusive. Call `cli_terminal_diagnostic` for each one. |

`CliTerminalDiagnostic` carries file, line, col, end_col, pass, id,
message and related as u32 values. An absent error path selects the
entry path. Line and col zero independently indicate absent coordinates.
Pass, id, message, file and related are IDs in the live dictionaries.
A rejected output request does not publish a prefix. A failed stage
keeps all errors in order. The host can format each original error or
forward a structured reload diagnostic.

[The consumer test](shared/terminal_compile_test.lsrk) opens the typed
terminal plan and checks every output byte, including preservation of
an earlier payload. The CLI oracle recomputes that input and the two
terminal-length positions from tests/it/plan_surface.rs. The producers
for read, load, terminal admission and checked compilation are separate
from this result interface.

## builder_index.lsrk

`CliIndexedBuilder` carries a binary index ID in place of three lists.
`cli_indexed_builder` copies the existing projection state with no index.
`cli_index_build` wraps cli_tree_builder_new and replaces the ID only
on success. The result counts the entire row including the five header
words (operation, parent, arm, node count, item count). Lend that exact
prefix to `cli_index_query` with the live ID. It edits only the first
three words and returns the byte count from cli_tree_members or the
same capacity or invalid-request error. One mutable query at a time.

## Line starts

[line_starts.lsrk](shared/line_starts.lsrk) uses `CliLineStarts`
(u32 source, first, count and length). `cli_lines_ensure` builds an
index for one immutable source, retaining a terminal empty line.
`cli_lines_find` selects its record. `cli_line_byte` returns the byte
offset from one-based line and column, or -1, -2 and -3 for invalid
line, column and offset respectively.

## Manifest rows

[manifest_rows.lsrk](shared/manifest_rows.lsrk) uses the frozen
`CliManifest`. `cli_manifest_keep` pins the JSON, id, name and
declaration flag. `cli_manifest_by_id` finds a declared row.
`cli_manifest_declared` supplies the optional auth argument.
`cli_manifest_document` replaces the expected JSON lease and rejects
a stale writer. JSON ownership stays with the document producer.

## Manifest build checks

[auth_build.lsrk](shared/auth_build.lsrk) uses `CliAuthBuild`
(u32 manifest, implicit and op, bool loaded).
`cli_auth_begin` distinguishes undeclared from declared input.
`cli_auth_reply` accepts the current parsed auth or kept-name reply.
Ops 0 through 4 denote absent auth, parse, explicit names, headers
and malformed auth. `cli_auth_required` selects the most specific
span. `cli_auth_header` accepts, refuses, requests explicit names
or rejects an out-of-order call with codes 0, 1, 2 and 6.

## Native hatch rows

[hatch_rows.lsrk](shared/hatch_rows.lsrk) uses `CliHatchRow`
(u32 word and platforms). Word IDs are the lexicographic ranks of
decoded spellings. `cli_hatch_begin` selects all platforms or an
empty list. `cli_hatch_platform` calls the Plan bit lookup.
`cli_hatch_add` validates the word with contract-lower and inserts in
order. Results 0, 1, 2 and 3 mean accepted, invalid, duplicate and
short storage. `cli_hatch_find` looks up a rank.

## Application builds for android/hybrid and semantics/difftest

Vendor `shared/application.lsrk`, `shared/compile_call.lsrk`,
`shared/shared.lsrk` and `vendor/plan/shared/records.lsrk` together.
The schema link resolves to the frozen root shared.lsrk. Keep the
original short file names in one staging directory. The plan codec
additionally needs `vendor/plan/shared/plan.lsrk`.

`cli_application_compile` starts a CliCompileCall. Supply a path for
a file build, source for in-memory input, or both for a replacement
at its original path. Use 4294967295 for absence. A file build can
request the source map. Advance with cli_compile_resume and keep the
ordered error and span arenas on refusal. On success use plan_save
on the selected PlanCodecView and its tables, then pass that exact
byte range to `cli_application_publish`. The caller lends a complete
encoded plan. The prefix check guards against mixing protocols.
`CliApplication` pins the range, source identity, map, kernel schema
digest and compiler identity for as long as the consumer uses it.

`cli_application_select` builds a `CliAppSchema` from the linked and
required masks. Bits 0 to 10 name images, video, dialogs, vectors,
layout motion, transforms, external links, native views, local calls,
dynamic colours and colour scopes. Native tables need both product
and native selection. Apple and portable icon modes can share one
compiled plan. The Apple preference is kept independently of the
feature tests. A disabled feature is observable even when compilation
succeeds.

`cli_application_admit` returns the one-based first missing bit in
the selected general or colour check, or zero. `cli_application_boot`
writes the three input words for android/hybrid session/boot.lsrk
ah_session_admit. Use tag 0 for general admission. For tag 1 follow
the three words with the binding IDs from the plan so Android can
inspect accent and scheme scopes. The engine still owns boot and
the diagnostic text. Link selection, compiler stage results and
the original plan tables come from their producers.
