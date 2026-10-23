# Source and runtime boundary

[observed] The trusted path is the actual Laser parser/checker → complete
selected-branch IR → Python symbolic interpreter → pinned Z3 UNSAT result.
The independent oracle uses the actual checked AST and Pilot evaluator; it
does not read that IR or the Python model. Agreement is correspondence testing,
not a theorem about the Rust implementation. Saved SMT2 is reproducibility
evidence, not an independently checked proof certificate.

## Entry and exit

[observed] The bridge checks the enclosing encoder loop and `Value.Int`
selector. An entry supplies an arbitrary `i64` and existing mutable byte list.
The decoded branch begins after the checked outer loop has read tag 2 and
successfully advanced its absolute cursor. The entry relation is therefore
`1 <= cursor <= min(input.len, size_max)`, with `input[cursor-1] == 2`.
The bridge checks those source operations and retains their IR. The theorem
quantifies over this entry relation; it does not prove heterogeneous traversal
through the other arms reaches every such state.

[observed] The decoder supplies an arbitrary immutable byte view and a prior
list of any of the four `Value` variants. `Continue` means this selected arm
finished, `None` means the source returned early, and `Trap` retains the actual
numeric or indexing code and state before the failed operation. A successful
arm is not the whole decoder's final `Some(values)` return. The outer loop,
UTF-8/string arms, native compilation and arbitrary heap aliasing are outside
this result.

## Numeric and storage contracts

[observed] [Primitive ranges](../../../crates/laser-sema/src/types.rs) and
[actual Pilot arithmetic](../../../crates/laser-pilot/src/numbers.rs) supply
the following contracts:

| Primitive | Checked range |
|---|---|
| `i64` | `-2^63 .. 2^63-1` |
| `i53` | `-(2^53-1) .. 2^53-1` |
| `size` | `0 .. 2^53-1` |
| `u8` | `0 .. 255` |

[observed] Pilot stores integers in signed i128. It evaluates arithmetic
operands in source order, checks every operation/cast against the target kind,
and uses arithmetic right shift. The model uses BV128 values and widened BV256
arithmetic so no overflow is erased by modulo reduction. The bridge preserves
the special checked interpretation of a directly negated integer literal.

[observed] [Value::size](../../../crates/laser-pilot/src/value.rs) directly
constructs a value from a host `usize`, without range validation. List/view
length builtins use it. Host lengths through `2^64-1` are therefore represented
as positive values; the decoder's subtraction can trap when the remaining
length exceeds `size_max`. Near `size_max`, a later cursor increment can trap
after successful payload reads. G05 proves the exact cursor, read count and
unchanged prior output for these cases. Direct real-Pilot numeric probes test
the primitive boundary without claiming to allocate giant lists.

[observed] [list.push](../../../crates/laser-pilot/src/builtins/collections.rs)
uses Rust `Vec::push`. [Method evaluation](../../../crates/laser-pilot/src/eval/call.rs)
prepares a receiver and writes it back after the builtin succeeds. Thus a
failed push does not commit that pending append, while earlier completed
pushes survive a later trap. [World::trap](../../../crates/laser-pilot/src/world.rs)
records failure and invalidates the world without erasing its heap. The oracle
captures that stored state before evaluator cleanup. This is an internal
observation used to check the selected branch's semantics, not a new public
recovery API for Laser programs.

[observed] The abstract append primitive preserves the old list prefix and
disjoint input. The entry requires valid typed storage, an immutable input
view and exclusive valid access to the mutable output, without invalidating
aliases or competing writes. Access/ownership violations outside those
premises are not claimed safe. G05 and G06 check universal input/output frames
within the premises, using arbitrary arrays and a free arbitrary prefix index.

## Fatal host failure

[observed] Rust allocation can abort during list growth, cloning, constructor
creation, frames or other evaluator operations. Pilot supplies no catchable
Laser allocation error for these operations. The model permits fatal host abort
at every interpreter transition, recording transition paths separately. It
also records the abstract maximum-capacity failure. These overapproximate
resource failure; they do not promise physically allocatable usize-sized
buffers or externally observable post-abort state.

[observed] The explicit capacity terminal retains the abstract state immediately
before its failed push. Additional solver facts about that ghost checkpoint's
length, completed pushes and frames are model diagnostics, not runtime
postconditions after fatal termination. The process's post-abort memory is
never an observable result promised by this experiment.

[inferred] The complete normal/None/Laser-trap statements are conditional on
the host reaching that outcome. This is the useful proof boundary for the
existing runtime: all selected source statements and checked failures are
accounted for, while resource availability, the Rust implementation and the
solver remain explicit assumptions. Removing those assumptions is separate
work; none is silently promoted into a checked theorem here.
