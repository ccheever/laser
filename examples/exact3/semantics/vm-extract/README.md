# vm-extract

Experimental port of the generic expression machine. Source the port
environment, set RUST_TREE to the pinned Exact3 checkout and run
`./check.sh`. Use `./check.sh bench` for the paired timing sample.

## Public interface and ownership

| Rust | K | Owner |
|---|---|---|
| lib.rs • pub mod machine | machine.lsrk and VmMachine native owner | K module and one independent session per evaluation |
| exact_plan::Opcode | PlanInstruction.op, VM opcode constants checked against Opcode::ALL | Plan wire byte, decoded by the supplied host |
| Instruction { pc, op, args, number } | vendored PlanInstruction { pc, op, arg0, arg1, arg2, number } | K copies all operands including raw binary64 bits |
| Trap { MissingCapability, StackUnderflow, TypeMismatch, RangeCount, PathParameter, UnwrapNone, BadField, BadScope, BadParam, Arity, WriteNotDeclared, BadJump, Malformed, NoResult, StringTooLong, Pending, ValueTooLarge, ValueTooDeep, IterationLimit, CallLimit, CallDepth } | VM trap response carrying PC and payload or propagated host error | K decides local failures and their order. Host retains its own exact failure until K publishes it |
| Kind { Number, Bool, Str, Unit, None, Some, List, Record } | VM kind tags with scalar bits or child count and indexed child requests | Host lends immutable views. K checks kinds and selects children |
| Num { Add, Sub, Mul, Div, Rem, Lt, Le, Gt, Ge } | VM numeric operation tags | K selects the operation |
| Val { Clone, kind, number, index, boolean, unit, none, num, negate, num_eq, str_eq, concat, str_cmp } | Value requests and replies to vm_exchange | Caller supplies the concrete value, scalar operations and string bound. K holds handles and decides all control flow |
| equal, equal_items | vm_equal traversal, including synthetic list roots for slices | K owns iterative comparison, first mismatch and optional result |
| Host::Extent | extent token | Host supplies the opaque Copy value |
| Host { fetch, code_len } | fetch and length requests | Host owns code. K advances pos and checks jumps |
| Host { string, load_slot, load_derive, load_resource, load_param, load_frame, resource_flag, resource_failure, mutation_failure, mutation_failed, pending_mutation } | read requests | K chooses operands, host owns environment and readiness |
| Host { some, list, record_len, record, native_props, arity, call } | constructor and roster requests | K checks stack, preserves order and chooses argument window. Host constructs V |
| Host { may_write, store, command, mutation_slot, send, refresh } | effect requests | K orders checks and issues effects. Host performs each requested operation |
| Host { steps, extent, kept, collected } | charge, extent and collection requests | K orders charges and keeps output. Host sets limits and builds the resulting V |
| Callback { pc, filter, start, end, list, len, next, out, extent, locals, caller } | VmCallback and arena suffixes | K owns frame, iteration, stack isolation, output and caller restoration |
| Machine { pos, stack, locals, callbacks }, new, Default::default | VmMachine, VmState, empty K arenas | K owns live state. A Rust caller transfers its public machine image on entry and receives it back on success or trap |
| exec, step, run | vm_exec, vm_step and run mode of vm_exchange | K dispatches, resumes, repeats and publishes. Host only answers requests |

Lengths and positions use portable u32. Widened operands stay u64 until
the corresponding check or explicit Rust truncation. The adapter owns
the concrete Val and Extent handle table for a call. Session teardown
drops private K storage. Semantic traps publish the same partial state
as Rust. Unexpected implementation failures discard the session.

## Measurement plan

Time repeated evaluations of a fixed arithmetic program from an empty
machine to Return with identical host and output checks. Alternate
optimized Rust and K via the adapter, recording raw times, paired median
and spread, a Rust repeat and process peak resident memory. Include
session creation and destruction. No shipping decision follows.

## Integration limit

The standalone workspace has no Rust test functions and no real Rust
dependent at this pin. Its extraction proofs apply to translated Rust.
The new differential client cannot establish rung 3.

First slice scaffolding totals 107 Rust lines in oracle and zero adapter lines.
