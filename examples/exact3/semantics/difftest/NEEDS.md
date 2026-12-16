# Provider requests

Paths below are relative to `semantics/difftest/src/`. Counts are original
physical lines per waiting row and per request. Requests overlap. A row
can call the owner indirectly through another difftest module.
The Base entries track local use of external libraries. They ask for
no new Exact3 type. Existing provider files are copied unchanged under
`vendor/` and compared with their sources by the crate check. A public
layout alone does not provide a checked session, parser or compiler.

| Owner | Type or result | K interface needed | Waiting rows (lines) | Lines |
|---|---|---|---|---:|
| exact-plan | Plan, SlotsId, TypesId, Value | Borrow the plan pools, signatures, field labels, paths, actions, operations, modules and resources by typed ID. Read and construct recursive typed values. | `finding.rs` (106), `lib.rs` (1010), `lowering.rs` (691), `observe.rs` (1268), `oracle.rs` (394), `receipt.rs` (221), `script.rs` (650), `settle.rs` (297), `suggest.rs` (514), `verify.rs` (1010), `walk.rs` (183) | 6344 |
| exact-core-eval | Trap, formatting, lower | Evaluate trials and format finite and nonfinite numbers and list sums consistently with the runner. | `arith.rs` (608), `gen/mod.rs` (422), `main.rs` (564), `observe.rs` (1268), `script.rs` (650), `settle.rs` (297), `suggest.rs` (514), `verify.rs` (1010) | 5333 |
| contract | Plan compilation, SourceMap, Diagnostic | Compile path/source or memory, preserve source IDs, refusal IDs and mapped spans. The driver exposes text and mapped path stages. Parsing, graph load and plan and map production still need live providers. | `expansion.rs` (530), `gen/mod.rs` (422), `lib.rs` (1010), `lowering.rs` (691), `property_corpus.rs` (128), `script.rs` (650), `verify.rs` (1010) | 4441 |
| contract | Lean embedding and checked emission | Supply the checked document and dependency queries to the published writer. Source and path admission, merging and type checking still require the compiler. The literal writer, proof driver and checked writers are available. | `expansion.rs` (530), `leanrun.rs` (459), `lib.rs` (1010), `lowering.rs` (691), `types.rs` (679), `verify.rs` (1010) | 4379 |
| base / serde_json | Value, String, [f64, 2] | Base 007 supplies JSON, pull and quote. Local consumers still need typed projections, serde error text and round-tripping including number bits. | `gate.rs` (389), `launch.rs` (53), `observe.rs` (1268), `property.rs` (672), `script.rs` (650), `settle.rs` (297) | 3329 |
| contract-syntax | PropertyDecl, PropertyForm, PropertyKind, StateComparison | Expose ordered property, predicate and comparison operands. | `finding.rs` (106), `property.rs` (672), `receipt.rs` (221), `script.rs` (650), `suggest.rs` (514), `verify.rs` (1010) | 3173 |
| contract-syntax | Expr, File, Stmt, Node, Span | Parse and expand into traversable mutable syntax rows. Preserve literal spellings, roles, source IDs and locations. | `script.rs` (650), `types.rs` (679), `verify.rs` (1010), `walk.rs` (183) | 2522 |
| exact-schema | PropId, SCHEMA_DIGEST | Read schema tags and exact revision digest. | `arith.rs` (608), `observe.rs` (1268) | 1876 |
| contract-syntax | TestDecl, Step, TapForm | Read step payloads, expected literals, method and span from one parsed file. | `script.rs` (650), `verify.rs` (1010), `walk.rs` (183) | 1843 |
| exact-plan-observe | persistence codec, PERSIST_LIMIT | Read and write nested typed values and persisted slots under the plan limit. | `observe.rs` (1268), `oracle.rs` (394) | 1662 |
| exact-data-seam | DataSource, Store | Resolve source, grants and STATE storage across host calls. | `observe.rs` (1268), `oracle.rs` (394) | 1662 |
| contract | SuggestionCheck, PropertyDecl results | The driver selects a declaration or error handle and sequences requests. Supply syntax rows, project checks, ordered Keep, Drop or Widen responses and diagnostics. | `property_corpus.rs` (128), `suggest.rs` (514), `verify.rs` (1010) | 1652 |
| exact-plan | PlanBuilder, Opcode | Build typed evaluator trials and enumerate encoded operations and writes. | `arith.rs` (608), `lowering.rs` (691) | 1299 |
| exact-plan-analysis | TIMER_FIRE_LIMIT | Expose the same fire limit to the due loop. | `observe.rs` (1268) | 1268 |
| exact-core-regions | mounted::EventError | Dispatch held input by slot and generation and preserve errors. | `observe.rs` (1268) | 1268 |
| exact-core-plan | Session, Due, WorkTarget | Due comparison, visit limits and dispatch selection are available. Boot, step, supply the live candidates, execute the chosen operation and drain receipts by CpSessionRoot. | `observe.rs` (1268) | 1268 |
| exact-core-link | boot_at_with_facts result | Link plan and boot at fixed facts with provider diagnostics. | `observe.rs` (1268) | 1268 |
| exact-core-data | HostFacts | Set and query typed facts before boot and after host effects. | `observe.rs` (1268) | 1268 |
| exact-core | SlotId, CoreVerdict, CoreFault | Observe mounted rows and refusal causes with generation and budget. | `observe.rs` (1268) | 1268 |
| exact-origin-state | time::Launch, Place, WallTime | Construct a launch from optional fixed wall and place, look up exact locale, seed and zone. os_wall and os_place validate components. | `launch.rs` (53), `oracle.rs` (394), `script.rs` (650) | 1097 |
| contract-types | Checked | Check all, including diagnostics and the edited type and expansion stores addressed by CtChecked. | `types.rs` (679) | 679 |
| contract-lower | AttrTarget | Expose handler, attribute and style tag lookups for edit exclusion. | `types.rs` (679) | 679 |
| base / sha2 | Sha256 | Base 007 supplies digest primitives. Local framing of receipt inputs remains. | `gate.rs` (389), `receipt.rs` (221) | 610 |
| exact-stdlib | trial functions | Run the same numeric and calendar operations on generated arguments. | `arith.rs` (608) | 608 |
| exact-motion | math | Evaluate sin and cos on the original bit patterns. | `arith.rs` (608) | 608 |
