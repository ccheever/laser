# Action and call checks

The application retains typed syntax and the caller's scope and
sink. The K providers borrow the corresponding arrays, choose the
next sibling query, publish the order of checks and own each
refusal. A failed buffer write discards the candidate result.
The adapter grows both loans and retries with the same input.

| Rust declaration | K entry | Result |
|---|---|---|
| tasks::child_owns | ct_calls_guard | Root and child names in the original suggestion |
| tasks::check_tasks, check_gate | ct_calls_schedule, ct_calls_guard | Ordered timer, gate and key selectors and diagnostics |
| tasks::sequences::check | ct_calls_schedule, ct_calls_guard, ct_calls_play | First child declaration or ordered checks with lazy inferred types |
| tasks::starts_from_request | ct_calls_request | Next refusal, instance or state span, resume index |
| posts::check_targets | ct_calls_posts | Ordered message and argument site selectors |
| calls::capture_count, captures, Scope::action_captures | ct_calls_captures | Capture prefix and full action table |
| calls::unknown_function, unquoted_token | ct_calls_unknown, ct_calls_token | Suggestions, refusal text and site |
| calls::infer_call | ct_calls_invoke, ct_calls_spec, ct_calls_return, ct_calls_error | Ordered dispatch, parameter constraints and result policy |
| calls::called_for_value, argument_type, prop_args, check | ct_calls_value, ct_calls_conflict, ct_calls_bind, ct_calls_recheck | Visible arguments, binding plan and lifted call policy |
| calls::refine | ct_calls_flow, ct_calls_refine | Scope visits, argument windows and pending refresh set |
| actions::Names::new, Index::get | ct_calls_index | Published first-declaration slots and ordinal |
| actions::check_body | ct_calls_block, ct_calls_read, ct_calls_local, ct_calls_shadow | Statement and scope visits and local errors |
| actions::check_body | ct_calls_statement, ct_calls_assign, ct_calls_branch | Provider calls, updates and nested block order |

The syntax provider lends the expression walk. K follows derives
then thunks and tracks visited aliases in the caller's scratch
loan. A request lookup retains the ordered map's priority. The
result starts the next lookup after the returned state. No message,
visited flag or selector escapes the call through a borrowed view.

The play provider reads an ordered shape loan and one expression
reply at a time. Repeated keys refuse before inference. Unbounded
and bounded lists are both accepted at the top level. The track's
own steps field must equal an unbounded list of records. An
otherwise valid ten-field step lacks pan. The tempo check inspects
the unary chain and preserves the sign of zero.

## Posts

`ct_calls_posts` takes views in the syntax walk's order and
a breadth-first loan of the statement trees. It builds the
canvas and frame index with the checks group's bucket helper.
A separate presence flag distinguishes an iframe with no id
from a computed id. K emits each failure in depth-first order
with its statement number and call or argument site. The
adapter materializes those errors into the caller's Sink.

## Function and action calls

K handles dispatch, spelling, capture tables, ranges and quoted
alternatives, argument windows, the first conflicting scalar and
the order of type refinements. The ABI lends the current scope and
function roster through typed projections. The installer retains
the inline Rust test and the public constant and bindings record.
An observation-only copy records the branches reached in `infer_call`
and the scope operations in `each_call`. Both application arms
compile without those observers and compare ordinary results,
including final action parameter tables. The case count therefore
differs between the direct replay and application runs.

## Action bodies

The K index publishes ordinal slots with first-declaration priority.
The block returns sites for declarations, reads, action-valued
arguments, execution and generated IDs. A rejected preliminary check
skips the rest of that site. The application lends syntax and
sibling replies to K, including inference, unification, collection
ownership and arm binding results. K chooses the visible declaration,
diagnostic, target kind and write, and orders the branch visits. The
adapter holds the original application scopes and applies the selected
changes. Each block receives a separate scope and local frame.

## Verification

Run `./check.sh` for a fresh harvest, direct K tests, independent
directed faults, Wasm, generated comparisons, disabled exports and
the unchanged type and analyzer suites. The original application
arm omits observer hooks. The generated application links the two
implementations under distinct module names and checks a fresh
export bit set at each iteration. The runner compares all projected
outputs and public errors before counting an iteration.

Run `./check.sh audit` to resample the K files with seed 1 and the
whole direct vector suite. The checked table separates equivalent
mutations from timeouts. Use `./check.sh bench` for the isolated
comparison and `../check.sh bench-joined` for the joined build.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 2710 |
| Rust projections | 833 |
| Rust adapter | 1344 |
| Rust benchmarks | 104 |
| Python | 620 |
| K private probes | 190 |
| Shell | 24 |
