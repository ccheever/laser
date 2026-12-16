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
| equal, equal_items | vm_equal and vm_equal_items over handles or borrowed slices | K owns iterative comparison, first mismatch and optional result |
| Host::Extent | extent token | Host supplies the opaque Copy value |
| Host { fetch, code_len } | fetch and length requests | Host owns code. K advances pos and checks jumps |
| Host { string, load_slot, load_derive, load_resource, load_param, load_frame, resource_flag, resource_failure, mutation_failure, mutation_failed, pending_mutation } | read requests | K chooses operands, host owns environment and readiness |
| Host { some, list, record_len, record, native_props, arity, call } | constructor and roster requests | K checks stack, preserves order and chooses argument window. Host constructs V |
| Host { may_write, store, command, mutation_slot, send, refresh } | effect requests | K orders checks and issues effects. Host performs each requested operation |
| Host { steps, extent, kept, collected } | charge, extent and collection requests | K orders charges and keeps output. Host sets limits and builds the resulting V |
| Callback { pc, filter, start, end, list, len, next, out, extent, locals, caller } | VmCallback and arena suffixes | K owns frame, iteration, stack isolation, output, caller restoration and both saved ranges |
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

## Build and replay

Use the port environment's LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and Rust toolchain. The check also
uses Python 3.9+, Node, kmutate and the configured Wasm toolchain.
Build just the persistent library without the Rust tree as follows.

```sh
mkdir -p "$CARGO_TARGET_DIR/vm-native"
d="$CARGO_TARGET_DIR/vm-native"
cat vendor/plan/records.lsrk opcode.lsrk machine.lsrk owner.lsrk > "$d/native.lsrk"
"$LASER" build "$d/native.lsrk" --owner VmMachine --release --lean \
  --emit-abi "$d/abi" --static-lib "$d/libvm.a"
```

The K files join in that order so the owner and its private arena
helpers share nominal records. The native binding's Session contains
one or more isolated slots. Create one slot per call, feed it through
`exchange`, then destroy it or drop the session. The portable test joins
the same core with the replay and storage probes in place of the native
facade. The vendored declarations are byte-identical to plan/shared.

The adapter uses an internal 11-word scratch packet. The initial command
and each reply occupy word 0 and following payload words. Use commands
1–4 to append stack, locals, collected output and callback frames,
5–8 for exec, step, run and equality, 0 for a successful completion and
9 for a host error. Commands 10–14 read the image and indexed elements.
Command 8 takes two handles or, with word 3 set to one, two slice
lengths. Command 14 returns the caller and output ranges in words 9
and 10. Each word contains a u32 start in its low half and an exclusive
end in its high half. K computes both ends from the next frame or the
active machine. The adapter can read frames in caller order.

Each session starts from the outermost caller, then its frame and output,
and ends with the active stack and locals. Only the adapter makes these
trusted calls. The packet is not an external bytecode format.

The method returns a status. Codes 0–4 report continuation between
instructions, return value, equality, VM trap or host trap. Code 5
discards the session on storage or transport refusal. Code 6 acknowledges
an image operation. Codes 10–22 and 30–59 request a Val or Host method.
Code 23 requests one item of a borrowed slice by side and index.
The first three output words give arguments, then pc, opcode and any
stack window. The host holds concrete values through the synchronous
call. No raw pointer survives an exchange.

The Rust test client is compiled twice. The first executable links the
unmodified source. The second keeps only its public declarations and
replaces every function and method body with the adapter. The harness
checks [fixed results](oracle/vectors.txt) against both and generates a
second group of binary64 cases on each run. Both signs of zero, infinity
and the smallest subnormal, plus a NaN with a payload, enter Number
through exec, step and run. They also enter negation and both sides of
numeric operations and equality. V::N stores the raw u64, so comparison
includes all result bits. The check obtains the floating-point answers
from the local Rust executable each time because invalid arithmetic can
produce different NaN bits across hosts. For both groups it checks
the adapter's [session packets](oracle/packets.bin) byte for byte.
Each packet file entry has a little-endian u32 byte size followed by
requests. Each request stores the two nonzero prefix lengths and returned
tag as bytes, then the input and output prefixes as little-endian u64s.
Trailing words must be zero. [The K replay](oracle/replay.lsrk) checks
all eleven words. Wire identities and leaf answers come directly from
Rust. The portable suite includes private storage tests.

Scaffolding comprises 788 Rust lines for the differential programs and
host, 34 for the native mutation replay and 425 for the adapter. The K
test helpers, scripts, generated bindings and vendored records do not
count as ported Rust. See [evidence](evidence.json), [coverage](coverage.csv)
and [limitations](research.md).
