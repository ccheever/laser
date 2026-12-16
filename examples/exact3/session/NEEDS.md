# Session dependency requests

Paths below are relative to the Exact3 root. Each count covers the
whole waiting file once in that row. The same file can need several
owners. The [local inventory](SEAMS.tsv) includes the shared K interfaces and their callers.
The neighboring api, host, ios, web and verify directories are separate
crate assignments.

| Owner | Owner's types | K operation needed by session | Waiting files | Lines |
|---|---|---|---|---:|
| contract/syntax | File, VisitSpans | Finish type declarations, deferred member calls and multi-error recovery in cs_source_read. Provide a traversal for comparing normalized trees with all source coordinates ignored. cs_file_cleared_equal preserves those coordinates. | session/src/authored.rs, session/src/edit.rs, session/src/edit_component.rs, session/src/condition.rs | 2828 |
| contract/cli | CompileSession, DevelopmentTable, ComponentLocations | Drive compilation of the active overlay at the original entry, discover reached imports and design paths, and lend the resulting development map with source ordinals and use-site locations. Compile an augmented wait source by path with native diagnostics. CliSourceTable already stores the loaded columns. | session/src/authored.rs, session/src/edit.rs, session/src/edit_component.rs, session/src/condition.rs, session/src/provenance.rs, session/src/paint_requests.rs | 3285 |
| kernel/style, exact-style | StyleProps, StyleId | Set a dynamic property after metric and theme lookup on the live node, including properties returning codec status 9 from ks_style_validate. Return the compiler diagnostic and resolved value on that snapshot. | session/src/edit.rs, session/src/edit_component.rs, session/src/paint_requests.rs | 2314 |
| exact-session-host | Identity, Place, Selected, SourceIdentity, SourcePosition, Located | Resolve mounted selection ranges and enclosing callers against one development snapshot. The host identity wire format alone cannot revalidate a selection | session/src/authored.rs, session/src/edit.rs, session/src/provenance.rs | 2231 |
| exact-session-host | Record, StyleChange, CompiledStyle | Supply typed host edit requests, values and checked style compilation handles | session/src/edit.rs, session/src/paint_requests.rs | 1797 |
| exact-session-host | lease::Holder, Registry, Claim, stage::Stage | Project the existing lease and stage protocol through host operations with errors, permissions and release acknowledgement. Use the existing host codecs for their portions | session/src/edit_stage.rs, session/src/handles.rs | 519 |
| exact-session-api | Requested, ProvenanceExpired | Project Requested from two paged channels using u64 offsets. Keep each RAM projection valid until the next exclusive write to its slot | session/src/abandoned.rs | 980 |
| exact-session-api | WorkHandle, OpenVerdict, Reply, Op, Answer, Refused | Provide lossless typed verdict and reply storage, including large result values and diagnostic lists. Keep the published wire schema | session/src/handles.rs, session/src/paint_requests.rs | 741 |
| exact-session-api | Until | Carry a checked wait plan, schema, expression and observed paths across a resident suspension | session/src/condition.rs | 182 |
| exact-engine-api | CapabilityInfo, Ticket, Work, Reply, Call, CallFailure | Lend CapabilityInfo by archive slot and generation and project typed deliveries and failures for overflow, pending work and fault hits | session/src/abandoned.rs, session/src/carried.rs, session/src/test_faults.rs | 1926 |
| exact-engine-carrier | Asked, Heard, Carrier | Lend queued payloads through module startup, process restart, notice and channel close | session/src/carried.rs | 634 |
| engine/core-engine, exact-engine-api | Detail, Declaration, SelectionMount, Exclusion, Mounted, Site | From the same live development snapshot, lend the Detail for a turn, declarations and caller places, scene and selection mounts including parent and source position, and test-ID exclusions. Retain the snapshot until ses_reader_result consumes the slot. The shell and mounted view tables lack this lookup. | session/src/provenance.rs, session/src/edit.rs | 1544 |
| diag | Diagnostic, Fix | Project ordered diagnostic consequences, multiple related ranges and file replacement fixes from a checked verdict into a retained K finding list. The v1 row provides one range, one related note and a command fix. | session/src/handles.rs | 386 |
| contract-syntax | Step, CallFailure, FetchFailure | Project fault steps from the driver into the retained failure selectors | session/src/test_faults.rs | 312 |
| exact-session-api | Request, Op, Reply, Answer, Refused, Code | Send and receive one typed request and reply, render foreign answer diagnostics and lend decoded payloads to the engine adapter | session/src/client.rs | 180 |
| exact-engine-api | Acknowledgement, Answered, CapabilityInfo, Question, Refusal, Reply, Revision, Ticket, Turn, Verdict, Viewport, Work | Project typed replies, pending work and cancellation lists for Engine methods with the caller's ownership | session/src/client.rs | 180 |

## Operations now available

The [vendor inventory](EXPORTS.md#published-dependencies) covers
the seven owners. The Plan owner supplies the component-use table,
ordered arguments and instruction cursor. Session can now read the
ordinal, code and derive table from one checked Plan. The remaining
link to a live SourceMap belongs to the compiler request above.

The lower owner publishes generation-scoped role overrides, both
vocabularies and a tuple store. Editing already constructs the Forma
role index in K from the schema. Keep the table in schema order and
retain its design generation. No further role vocabulary is requested.
The session command and edit paths can use the diagnostic renderer,
range and command fix fields. Full verdict findings still need the
additional payloads in the table.

The partial carried_tests.rs and wait_conditions.rs rows also need a
reliable pipe test and a dedicated iOS simulator respectively. Those are
test conditions. No shared type can provide them. Unfiltered stock test
failures remain recorded in [the lead report](REPORT.md).

## Image measurements

The inbound exact-image-api request from engine/core-engine uses
the existing six-word engine/api representation. Its private
EaImageSize stays with engine/api. Session provides the transaction
rows in [shared/image_projection.lsrk](shared/image_projection.lsrk).
The layout turn remains with exact-core-plan. The consumer's 674
lines are outside the session inventory.
