# Core evaluator in Laser K

Experimental interface at Exact3 fa6a2bcc. This table specifies the destination
of every public item. See coverage.csv for implementation status. K files sharing
private records are concatenated in dependency order. Public test functions
keep the driver's required test_ prefix.

| Exact3 item | K counterpart and state owner |
|---|---|
| ValueSize (bounds::Size), container, remaining, add, add_value | CeSize, ce_container, ce_remaining, ce_add, ce_add_value. K counts expanded nodes, bytes and depth at construction, including repeated children. |
| ValueError, ONE_NAN, held_bits, check_value, one_nan | ce_check_value status, CE_NAN, ce_held_bits, ce_one_nan. K value storage owns normalized copies. |
| same, equal, equivalent | ce_same, ce_compare with numeric or bit comparison. Borrow immutable value handles. |
| QuestionSite, ReadSite, Trap, at, asking, request_message, constraint, message, refused | CeTrap with site and cause handles, ce_at, ce_asking, ce_request_message, ce_constraint, ce_message, ce_refused. K owns failures with original byte position. |
| Demand (Observe, More, Retry, MoreOrRetry, Refresh), merge, ResourcePart | K tags, ce_merge. Scope owns committed demand and resource values. |
| Scope.slot, derive, component_prop, executable, cut, param, index, bound, item, resource, resource_failure, mutation, mutation_failure, routes, clock, geometry, reads | ce_scope reads plan and caller-supplied capabilities, records observations. Caller owns external state and capability results. |
| Scope.store, demand, send, command, refuse, note_route_reset | K scope effect log in execution order. Caller owns integration with external services. |
| routes (exact_core_route re-export) | K routing data at scope boundary. Route table and launch are dependency responsibilities. |
| Step.run, pc, operand, projected_length | CeStep dispatch tag, byte index and raw u64 operand, ce_projected_length. K owns lowered program. |
| Frame.plan, scope, run, run_at_depth, run_with_locals, run_marked | ce_run with plan tables, scope, initial depth, locals and marker inputs. K frame owns stacks, callbacks, shared fuel and result. |
| instruction, lower, linked_body, supported_opcode, supports, handler | ce_instruction, ce_lower, ce_linked_body, ce_opcode table. K checks wire reads, packing and jumps before evaluation. |
| op.number, string, load_slot, load_derive, store_slot, finish, native_props | ce_run step dispatch. Frame publishes at return. |
| op.load_resource, pending_resource, failure_resource, failed_resource, current_resource, has_more_resource, capped_resource, pending_more_resource, failed_more_resource, failure_more_resource, refresh, more, retry, pending_mutation, failed_mutation, failure_mutation, send, command | ce_scope with resource or mutation tag. Frame validates operands and depth before effects. |
| op.bind, local, drop_local, map, filter | ce_callback, ce_begin, ce_resume. Frame owns suspended caller, local floor, index and unpublished list. |
| op.unit, boolean, param, index, item, bound, field, concat, add, mul, div, neg, equal, jump, conditional, none, some, record, list, greater, not, if_none, pop, unwrap, sub, rem, less, at_most, at_least | ce_expression by opcode. Frame owns operands and next instruction. |
| calls.supports, handler | ce_roster, returning an arity and dispatch tag. |
| calls.top, push, go, select, stack, open, back, search_param, replace, reset, depth, params, fragment, encode_route_segment, encode_uri_component | ce_call routing and encoding cases. Scope owns refusal and reset observations. |
| calls.performance_now, frame, measure | ce_call scope capability reads. |
| calls.to_fixed, format_time, format_decimal, format_date, format_number, format_day, calendar_diff | ce_call formatter cases. K owns temporary digits and date fields. |
| calls.to_string, length, range, join, slice, includes, parse_number, concat, at, first, max, trim, min, floor, is_empty, index_of, round, ceil, starts_with, replace_all, escape_html, sort_by, split, ends_with, flat, sum, to_lower_case, to_upper_case, sin, cos | ce_call by roster tag. Frame owns arity checks, charge, new values and publication. |
| format_number (crate root), untyped, native_props.serialize | ce_number, ce_untyped, ce_serialize. K owns decimal conversion, JSON escaping and schema traversal. |
| format.formatting (also root), format_date, format_day, format_number, fixed, decimal | ce_format and date, day, number, fixed and decimal branches. Caller lends locale records. |
| strings.order, TooLong, slice, replace_all, index_of, pieces, split | ce_order, length refusal status, ce_slice, ce_replace_all, ce_index_of, ce_pieces, ce_split. K owns UTF-16 conversion and pending surrogate. |
| lists.JoinError, join_into, concat, slice, position, index_of, flat_len, flat, sum, sort_by | ce_join status, ce_list_concat, ce_list_slice, ce_find with SameValueZero or strict equality, ce_flat_len, ce_flat, ce_sum, ce_sort. K owns child indices and sort buffers. |

Portable indices are u32. Numeric payloads and byte budgets use u64.
The caller lends input and destination slices. K allocates temporary storage
and releases it on return. Only a successful return publishes output unless
the operation explicitly reports partial progress. Discard scratch and assume
unknown charge after a runtime trap. Rust stays in production. Files under
oracle/ are test scaffolding and do not implement evaluator behavior.
