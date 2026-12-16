# Contract lowering entry

The table describes the interface, including pending work. See
[coverage.csv](coverage.csv) for implemented paths and [NOTES.md](NOTES.md)
for producer requirements. Build with `./check.sh` from this directory
in the port environment, with RUST_TREE pointing at the pinned checkout.

| Rust item | K counterpart | Owner |
|---|---|---|
| cx, StopMode (RetentionOnly, BeforeView, FirstRefusal) | ClStopMode, cl_cx_stops_at_retention, cl_cx_stops_before_view, cl_cx_stops_at_refusal | Job, optional tag or CL_NONE |
| LowerOptions (declared_views, stop, keep_design_scan, offered_design_scan, observe_icon_paths) | ClLowerOptions, cl_cx_from_options | Caller transfers views and scan to the fresh context |
| LowerCapture (icon_paths, retention, synthetic_candidates, rows, left, design_scan) | ClLowerCapture, cl_cx_take_capture | Receiver takes six handles after the body, even on refusal |
| LowerCx | ClLowerCx | Job lends to lowerer, restores before final diagnostics, drops uncaptured state |
| ComponentTier (Inline, Defs, Frames), default Defs | ClComponentTier, cl_component_tier_default | Caller, tags 0 through 2 |
| ComponentTier::compiles_defs, compiles_frames | cl_component_tier_compiles_defs, cl_component_tier_compiles_frames | Pure tier queries |
| LoweredPlan (Ordinary, Collection) | ClLoweredPlan | Recipient releases plan, optional encoded bytes and mapped sites together |
| lower, lower_inline, lower_at_tier | cl_lower, cl_lower_inline, cl_lower_at_tier | Job selects first refusal and Web |
| lower_all, lower_all_inline, lower_all_with_options | cl_lower_all, cl_lower_all_inline, cl_lower_all_with_options | Job selects capture, profile and tier. Warning recipient retains independent output |
| lower_admitted, lower_admitted_with_options | cl_lower_admitted, cl_lower_admitted_with_options | Caller lends manifest and root. Job may acquire an origin |
| lower_with_collection_port, lower_with_collection_port_mapped | cl_lower_with_collection_port, cl_lower_with_collection_port_mapped | Job selects unmapped or mapped with omissions |
| lower_with_collection_port_captured, lower_with_collection_port_finalizing_account | cl_lower_with_collection_port_captured, cl_lower_with_collection_port_finalizing_account | Origin owns finalization and encoding. Caller supplies account operation |
| lower_for_port_tier, lower_with_sites, lower_body, finish_lower_result | cl_lower_for_port_tier, cl_lower_with_sites, cl_lower_body, cl_finish_lower_result | One checked generation lends input, owns pending builder, releases on rejection or cancellation |
| Lowerer, DeclaredFont, FontUse, IMPLIED, style_row, prop_row | ClLowerer, ClDeclaredFont, ClFontUse, CL_IMPLIED, cl_style_row, cl_prop_row | Job owns indices, assembly, scope and element work frames. Builder owns committed rows |
| Lowerer.fixed, ty_ids, static_data_derives, canvas_targets | ClEntryMemo, cl_entry_memo_access | K stores sorted rows and key bytes. Fixed style misses use base_float. Independent sessions separate derive IDs and combined canvas names. |
| LowerCx.icon_paths and candidates | ClEntryCapture, cl_entry_capture_step | Per-field K byte and row arenas own pending output until a successful drain. |
| finish_lower_result with separate sources | cl_entry_batches | K selects from three pools. Caller retains the original Plan and diagnostic payloads. |
| BASE_SCALE, MAX_REFUSALS, Vec<LowerError>::from | CL_BASE_SCALE, CL_MAX_REFUSALS, cl_err_one | Program tables and job diagnostic storage |
| package_line | cl_package_line | Pure band lookup |
| with_package_designs, join_package_designs | cl_with_package_designs, cl_join_package_designs | Design owner merges into application store and transfers result |
| package_references | cl_package_references | Design owner borrows folding and parameter identities, returns ordered errors |

The public modules and re-exports from other files keep the K names and
owners in the [crate table](../README.md). Shared projections use the frozen
[declarations](../types.lsrk). Private owner rows live next to their operations.
A suspended job holds IDs into its generation.
No borrow across a call is stored in the job. Traps discard private state
and lose the exact charge. No adapter or oracle counts toward the port.

## Running the checks

Use `./check.sh fast` to replay the committed vectors and private tests
without Rust. The default `./check.sh` builds the unmodified reference
offline and checks the stock corpus, K replay, mutations and integrated
suites. For a changed owner or diagnostic file run
`./check.sh focused memo`, `./check.sh focused capture` or
`./check.sh focused batches`. Each runs the three test arms, a Wasm
replay and a reduced comparison with 4,096 generated inputs. Use
`./check.sh sweep NAME` with that same stem for a changed leaf. The
fast stage runs Wasm alone. The six-file archive is checked against
the original compiler, program, shared prefix, vectors and tests.
`./check.sh bench` prints paired package lookup samples and
the combined process peak RSS in the host's getrusage units.

The entry ABI covers the component predicates, options, stop and drain
operations, package_line, hole and provenance guards, expansion choices,
row depth and description-list context, fixed constants and name
indices, raw path and expression capture, and final refusal ordering.
The adapter calls the K evaluator in styles for keyframes::constant.
The Rust test programs, public signature types and physical typed
payloads remain in the overlay. The adapter exposes the two Rust const
tier predicates as runtime methods there. Their original const-call
surface is outside this experiment. [Integration notes](NOTES.md)
describe the open visitors and unconnected K jobs.

The harness records 106 boundary and option vectors in vectors.tsv.
A dash in the final TSV field represents the absence of a gate message.
The three integration binaries contribute 34 cases in fixtures.tsv.
Input records include source, design text and press edits. Results
include encoded Plan SHA-256, site presence, refusal order and requested
warnings. K checks the claimed decisions. The integrated fixture run
also uses Rust. A matching digest does not establish a K-owned plan.
The separate constant compatibility test checks each generated value
against its test-local Rust evaluator.

Use `./check.sh constants` for the support test harvest and replay, or
`./check.sh constants-fast` to replay the stored graphs without a Rust
tree. The default command also runs this comparison. Each row of
[constants.tsv](oracle/constants.tsv) holds the linked graph, input
expression and test-local answer. Rust parses the input and projects
nodes. K resolves function calls and evaluates the expressions.
The parity test runs [the evaluator](../styles/fold.lsrk) from the
styles group, with no Rust code in the replay. The large final batch
uses a 512 KiB Wasm test stack for its 256 KiB output loan.

## Counting the work

The nine production files in [sources.txt](sources.txt) total 512 lines.
The following scaffolding is excluded. Counts are physical lines.

| Purpose | Rust | Python | K | JavaScript | Shell |
|---|---:|---:|---:|---:|---:|
| Harness, tests and benchmark | 467 | 688 | 412 | 24 | 9 |
| Disposable adapter, including fault probes | 244 | 284 | 0 | 0 | 0 |

The separate repro directory contains 63 lines of K outside the build.
The adapter also stages a 14-line pack fragment from the lead's
error adapter and 213 lines of graph and fold projection from styles
before removing tracing and adjusting imports. Generated bindings
and staged dependencies are excluded. [Evidence](evidence.json)
records compiler and reference pins, the sampled mutation campaign,
the two suite totals and observed calls. Only paths that use the
adapter at runtime contribute to the partial rung 3 claims. For
example, package_line and the capture drain also have direct probes
because the two unmodified suites do not call those exports.
