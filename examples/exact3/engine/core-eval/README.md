# Core evaluator in Laser K

Experimental interface at Exact3 fa6a2bcc. The table maps the public interface to K. See coverage.csv for implementation status. K files sharing
private records are concatenated in dependency order. Public test functions
keep the driver's required test_ prefix.

| Exact3 item | K counterpart and state owner |
|---|---|
| ValueSize (bounds::Size), container, remaining, add, add_value | CeSize, ce_container, ce_remaining, ce_add, ce_add_value. K counts expanded nodes, bytes and depth at construction, including repeated children. |
| ValueError, ONE_NAN, held_bits, check_value, one_nan | ce_check_value status, CE_NAN, ce_held_bits, ce_one_nan. K value storage owns normalized copies. |
| same, equal, equivalent | ce_same, ce_compare with numeric or bit comparison. Borrow immutable value handles. |
| QuestionSite, ReadSite, Trap, at, asking, request_message, constraint, message, refused | An eight-word descriptor with reader and question tags, ce_at, ce_asking, ce_request_message, ce_constraint, ce_message, ce_refused. K owns failures with original byte position. |
| Demand (Observe, More, Retry, MoreOrRetry, Refresh), merge, ResourcePart | K tags, ce_merge. Scope owns committed demand and resource values. |
| Scope.slot, derive, component_prop, executable, cut, param, index, bound, item, resource, resource_failure, mutation, mutation_failure, routes, clock, geometry, reads | ce_drive issues scope requests after plan checks. The scope records observations. Caller owns external state and capability results. |
| Scope.store, demand, send, command, refuse, note_route_reset | ce_drive suspends once per effect in execution order. Caller owns integration with external services. |
| routes (exact_core_route re-export) | ce_routes consumes projected table rows. Rust supplies the Routes object and launch state. |
| Step.run, pc, operand, projected_length | ce_lower dispatch tag, byte index and raw u64 operand, ce_projected_length. K owns lowered program. |
| Frame.plan, scope, run, run_at_depth, run_with_locals, run_marked | ce_drive with plan tables, scope, initial depth, locals and marker inputs. K frame owns stacks, callbacks, shared fuel and result. |
| instruction, lower, linked_body, supported_opcode, supports, handler | ce_instruction, ce_lower, ce_linked_body, ce_opcode table. K checks wire reads, packing and jumps before evaluation. |
| op.number, string, load_slot, load_derive, store_slot, finish, native_props | ce_dispatch. Frame publishes at return. |
| op.load_resource, pending_resource, failure_resource, failed_resource, current_resource, has_more_resource, capped_resource, pending_more_resource, failed_more_resource, failure_more_resource, refresh, more, retry, pending_mutation, failed_mutation, failure_mutation, send, command | ce_dispatch with resource or mutation tag. Frame validates operands and depth before effects. |
| op.bind, local, drop_local, map, filter | ce_callback, ce_begin, ce_resume. Frame owns suspended caller, local floor, index and unpublished list. |
| op.unit, boolean, param, index, item, bound, field, concat, add, mul, div, neg, equal, jump, conditional, none, some, record, list, greater, not, if_none, pop, unwrap, sub, rem, less, at_most, at_least | ce_expression by opcode. Frame owns operands and next instruction. |
| calls.supports, handler | ce_roster checks arity and ce_lower packs the dispatch tag. |
| calls.top, push, go, select, stack, open, back, search_param, replace, reset, depth, params, fragment, encode_route_segment, encode_uri_component | ce_call routing and encoding cases. Scope owns refusal and reset observations. |
| calls.performance_now, frame, measure | ce_call scope capability reads. |
| calls.to_fixed, format_time, format_decimal, format_date, format_number, format_day, calendar_diff | ce_call formatter cases. K owns temporary digits and date fields. |
| calls.to_string, length, range, join, slice, includes, parse_number, concat, at, first, max, trim, min, floor, is_empty, index_of, round, ceil, starts_with, replace_all, escape_html, sort_by, split, ends_with, flat, sum, to_lower_case, to_upper_case, sin, cos | ce_call by roster tag. Frame owns arity checks, charge, new values and publication. |
| format_number (crate root), untyped, native_props.serialize | ce_number, ce_untyped, ce_serialize. K owns decimal conversion, JSON escaping and schema traversal. |
| format.formatting (also root), format_date, format_day, format_number, fixed, decimal | ce_format_plan, ce_format and date, day, number, fixed and decimal branches. Caller lends locale records. |
| strings.order, TooLong, slice, replace_all, index_of, pieces, split | ce_order, length refusal status, ce_slice, ce_replace_all, ce_index_of, ce_pieces, ce_split. K owns UTF-16 conversion and pending surrogate. |
| lists.JoinError, join_into, concat, slice, position, index_of, flat_len, flat, sum, sort_by | ce_join status, ce_list_concat, ce_list_slice, ce_find with SameValueZero or strict equality, ce_flat_len, ce_flat, ce_sum, ce_sort. K owns child indices and sort buffers. |

Portable indices are u32. Numeric payloads and byte budgets use u64.
The caller lends input and destination slices. K allocates temporary storage
and releases it on return. Only a successful return publishes output unless
the operation explicitly reports partial progress. Discard scratch and assume
unknown charge after a runtime trap. Rust stays in production. Files under
oracle/ are test scaffolding and do not implement evaluator behavior.

## Running the checks

From the prepared lane root, with both pinned checkouts and the lane toolchain available, run

```bash
source /home/ccheever/k-port/lanes/engine-core-eval/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/engine/core-eval"
./check.sh
```

The script regenerates the Rust input corpus, builds the joined K sources
in `modules` order, runs the native oracle, verifies with Lean, builds
and runs Wasm, replays the corpus under `laser test`, tries the edits in
`oracle/mutate.py` and tests the Rust adapter. It writes `evidence.json`
only after all commands succeed. Intermediate files, binaries, generated
Rust bindings, vector files and logs live in lane scratch. The three
panic-hook messages in harvest.log come from the reference's deliberately
unchecked string lookup. Its test catches and counts them.

`./check.sh bench` runs only the named UTF-16 comparison workload after
building the reference and K libraries. See research.md for the single
recorded run. Use a separate lane scratch directory for concurrent jobs.

## Wire and lifetimes

- Pass one dispatch word and one operand per lowered instruction. The
  high half of the dispatch word holds the byte offset. The low bytes
  identify the opcode and call, with the next two bytes reserved for
  outer markers. K checks jumps and table references.
- Text is counted UTF-8. A number holds its eight raw little-endian
  bytes. Each record or list carries a u32 count and consecutive tagged
  children. Values at the public boundary have to end exactly at the
  slice end. The plan projection starts with six table lengths, followed
  by record widths and an optional route table. The independent type
  projection is documented in value.lsrk.
- Start ce_drive with 17 zero words, setting word 1 to the step count
  and word 2 to the call depth. The first reply may supply outer locals.
  One job owns those words and all borrowed storage until completion.
  Keep offsets, stack, byte storage and code unchanged across requests.
  K writes the next instruction, stack pointers, locals, callback
  suspension points and budget. ce_enter and ce_leave transfer the two
  work counters between nested frames.
- Status zero publishes bytes at the half-open range in words 12 and
  13. Ordinary failures 1 through 20 carry the PC, opcode and detail in
  words 10 through 12. Status 100 plus an opcode asks the caller to
  perform one operation. Codes 161 through 166 cover external handlers,
  projected reads, binding and observing markers, route refusal and
  successful reset. The host supplies a value or empty acknowledgement,
  or propagates its failure. No reply pointer is retained. Discard a
  failed job without replaying effects. CE_SPACE reports insufficient
  backing storage and is distinct from a program limit.

## Accounting and limits

Of 14 rows, nine source files are complete, two partial and all three
test files replayed. Rung 3 covers 13 rows, including the exercised
subset of lib.rs. calls.rs stays at rung 2 because ordinary calls were
exercised by the differential workload. No independent review is claimed.

The adapter projects the public route rows. Private rooted and redirect
data, arbitrary nested error contexts, general callback interoperation
and sharing of every subvalue across the ABI remain incomplete. Buffers
bound a run independently of the language's limits. The adapter is test
infrastructure. It uses the pinned Rust value, scope and plan types, with
K dispatch tokens in place of Rust evaluator bodies.

The oracle has 1,269 source, script and manifest lines and the adapter
has 1,060 lines, counted with wc -l. check.sh adds 27 lines. The two
Cargo lockfiles add 1,608 and 1,618 lines. These counts exclude generated
bindings, projected declarations, the original tests and generated inputs.
None of this scaffolding contributes ported source lines.
