# Session dependency requests

Paths below are relative to the Exact3 root. Each count covers the
whole waiting file once in that row. The same file can need several
owners. The [local inventory](SEAMS.tsv) contains only session types.
The neighboring api, host, ios, web and verify directories are separate
crate assignments.

| Owner | Owner's types | K operation needed by session | Waiting files | Lines |
|---|---|---|---|---:|
| contract-syntax | File, Node, Attr, Expr, Span, VisitSpans | Parse and normalize arbitrary source with diagnostics, provide the live document for a capture and compare trees ignoring coordinates | session/src/authored.rs, session/src/edit.rs, session/src/edit_component.rs, session/src/condition.rs | 2828 |
| contract | Source, Origin, CompileError, DevelopmentTable, ComponentLocations | Discover imports and design paths, compile an overlay at the original entry with the development map and resolve use sites. Accept augmented wait source by path with native diagnostics | session/src/authored.rs, session/src/edit.rs, session/src/edit_component.rs, session/src/condition.rs, session/src/provenance.rs, session/src/paint_requests.rs | 3285 |
| exact-plan | Plan, Code, ComponentUsesId, Instruction | Read typed component use bindings, source ordinals and issued expressions on the same plan. The waits group already vendors the observation codec | session/src/edit.rs, session/src/edit_component.rs | 1959 |
| exact-kernel-style, exact-style | StyleId and property vocabulary | Resolve property literals and style reads with the same vocabulary and diagnostics as the style compiler | session/src/edit.rs, session/src/edit_component.rs, session/src/paint_requests.rs | 2314 |
| exact-session-host | Identity, Place, Selected, SourceIdentity, SourcePosition, Located | Resolve mounted selection ranges and enclosing callers against one development snapshot. The host identity wire format alone cannot revalidate a selection | session/src/authored.rs, session/src/edit.rs, session/src/provenance.rs | 2231 |
| exact-session-host | Record, StyleChange, CompiledStyle | Supply typed host edit requests, values and checked style compilation handles | session/src/edit.rs, session/src/paint_requests.rs | 1797 |
| exact-session-host | lease::Holder, Registry, Claim, stage::Stage | Project the existing lease and stage protocol through host operations with errors, permissions and release acknowledgement. Use the existing host codecs for their portions | session/src/edit_stage.rs, session/src/handles.rs | 519 |
| exact-session-api | Requested, ProvenanceExpired | Project Requested from two paged channels using u64 offsets. Keep each RAM projection valid until the next exclusive write to its slot | session/src/abandoned.rs | 980 |
| exact-session-api | WorkHandle, OpenVerdict, Reply, Op, Answer, Refused | Provide lossless typed verdict and reply storage, including large result values and diagnostic lists. Keep the published wire schema | session/src/handles.rs, session/src/paint_requests.rs | 741 |
| exact-session-api | Until | Carry a checked wait plan, schema, expression and observed paths across a resident suspension | session/src/condition.rs | 182 |
| exact-engine-api | CapabilityInfo, Ticket, Work, Reply, Call, CallFailure | Lend CapabilityInfo by archive slot and generation and project typed deliveries and failures for overflow, pending work and fault hits | session/src/abandoned.rs, session/src/carried.rs, session/src/test_faults.rs | 1926 |
| exact-engine-carrier | Asked, Heard, Carrier | Lend queued payloads through module startup, process restart, notice and channel close | session/src/carried.rs | 634 |
| exact-core-engine, exact-engine-api | CoreEngine, Detail, Declaration, SelectionMount, Exclusion, Mounted, Site | Borrow the same development snapshot for location queries and selected edits, including callers, node rows and exclusions | session/src/provenance.rs, session/src/edit.rs | 1544 |
| exact-diag | Diagnostic, Fix, Range | Construct session findings and edit ranges, attach fixes and project the checked diagnostic payload | session/src/edit.rs, session/src/handles.rs | 1828 |
| contract-lower | Forma role vocabulary | Supply the exact role table to the existing exact-forma edit names and resolve functions. Retain the index with the design snapshot | session/src/paint_requests.rs, session/src/edit.rs | 1797 |
| contract-syntax | Step, CallFailure, FetchFailure | Project fault steps from the driver into the retained failure selectors | session/src/test_faults.rs | 312 |
| exact-session-api | Request, Op, Reply, Answer, Refused, Code | Send and receive one typed request and reply, render foreign answer diagnostics and lend decoded payloads to the engine adapter | session/src/client.rs | 180 |
| exact-engine-api | Acknowledgement, Answered, CapabilityInfo, Question, Refusal, Reply, Revision, Ticket, Turn, Verdict, Viewport, Work | Project typed replies, pending work and cancellation lists for Engine methods with the caller's ownership | session/src/client.rs | 180 |

The syntax owner now supplies the [document API](../contract/syntax/EXPORTS.md).
Editing vendors shared/document.lsrk unchanged and uses its checked
attribute and span reads for a live tree. Its parser still requires
grammar results and normalization. Editing now uses the Plan reader,
the unsettled derive decoder, Contract's component view resolver and
binding queries. It still needs to borrow these from the compiler
on the same capture as the source map. The adapter projects
the tables. K evaluates the static ID on the borrowed plan.

The style owner's scale name, role and theme readers now admit or
refuse compiled literals in editing. Editing uses the K vocabulary and property codec. The dynamic
property write and metric lookup still need a live K connection. The CLI forma_uses name matcher is a local stand-in
documented in [research.md](research.md).

The Forma owner already supplies `forma_edit_names` and
`forma_edit_resolve`. Reuse them with their original dependencies for
the design cache. The existing base snapshot provides text, numeric
and JSON primitives. Neither needs a session-local type declaration.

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
