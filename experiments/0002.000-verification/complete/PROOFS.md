# Complete integer branch experiment

[observed] This sidecar consumes `laser-codec-integer-complete-ir-v1`, emitted
by the repository parser/checker bridge. It executes every translated statement
in the selected `Value.Int` encoder and tag `2` decoder branches. It preserves
absolute input indices, source operation order, conditional and short-circuit
evaluation, checked arithmetic and casts, each cursor write, `return None`, and
every output push. It adds no production language or evaluator feature.
The scope follows [LLP 0002.002 §6](../../../llp/0002.002-cheaper-formal-verification.research.md#6-how-to-find-out-whether-this-is-cheaper).
The source is [codec.lsr](../../../examples/key_encoder/codec.lsr); primitive
correspondence is based on [numbers.rs](../../../crates/laser-pilot/src/numbers.rs),
[expression evaluation](../../../crates/laser-pilot/src/eval/expr.rs),
[statement evaluation](../../../crates/laser-pilot/src/eval/stmt.rs),
[collection primitives](../../../crates/laser-pilot/src/builtins/collections.rs),
and [numeric storage](../../../crates/laser-pilot/src/value.rs).

[observed] `semantics.py` provides the symbolic interpreter and
`concrete_result(ir, branch, n=..., input=..., offset=..., output=...)` for
successful-host differential checks. The concrete result includes the exact
`Continue`, `None`, `Trap`, or explicit capacity `HostAbort` status, trap code,
absolute final offset, output list including its prior prefix, ordered completed
pushes, ordered successful reads, and source spans. A completed selected decoder
branch is `Continue`; it is not the whole decoder's `Some(values)` return.

[observed] `proofs.py` performs one complete symbolic expansion of the actual
fixed source loops. Nine encoder pushes and eight decoder reads are program
bounds, not sampled loop cutoffs. Other source-constant loop bounds up to the
experiment's expansion resource limit are interpreted with their actual value;
larger bounds yield `unsupported`, never a proof at a smaller bound. Guards of
`9`, absolute `input[0]`, and direct absolute cursor observations are translated
and evaluated; their obligations may fail. They are not rejected simply for
violating the frozen codec specification.

[observed] Solver claims use Z3 package `4.15.3.0`, library `4.15.3`. `unsat` is
trusted. There is no Lean proof, independently checked certificate, or proved
source translator. Saved compressed SMT2 inputs reproduce the queries but are
not certificates. Every query retains its status, direct goal dependencies,
elapsed wall/CPU time, solver statistics, and counterexample or unknown reason.
An unproved prerequisite prevents a dependent claim from being reported proved.
The artifact binding includes the source and complete IR hashes; the enclosing
runner binds translator, parser/checker, semantics, solver, and other inputs.

[observed] Numeric terms use signed BV128 to match Pilot's `i128` value storage.
Addition, subtraction, and multiplication widen to BV256 before checking the
actual source expression's primitive range and narrowing. Shifts check their
source-kind count; right shift is signed. Bit operations act on the actual
two's-complement storage value. This representation covers all `i64` inputs
and every nonnegative 64-bit host length without signed BV64 misinterpretation.
Input bytes are an unrestricted array into BV8, so byte validity needs no
quantifier. The old encoder prefix is an arbitrary byte array; the old decoder
prefix is an arbitrary array of the actual four-variant Value datatype, with
64-bit Int payloads. No sampled buffer-length cutoff is used.

[observed] Pilot's `Value::size(usize)` does not check the nominal size range.
Consequently `input.len()` may denote a positive value above `2^53-1` in the
host-length overapproximation. The proof models that behavior instead of silently
restricting every buffer to the nominal size maximum. Decoder entry is immediately
after the outer loop's successful tag read and advance:
`1 <= cursor <= min(input_length, 2^53-1)`, with byte `cursor-1` equal to `2`.
The input length and prior output length range over `0..2^64-1`. The type/ownership
entry premises require a valid immutable input view and a uniquely reserved,
disjoint mutable output place; arbitrary aliases are not modeled.

[observed] Successful list push appends one item and preserves the old prefix
and disjoint state. Actual host allocation may fatally abort during argument or
receiver cloning, Vec growth, constructors, frames, heap operations, or other
evaluator transitions. The model permits fatal host abort at any transition as a
safe resource-failure overapproximation. It invents no catchable Laser allocation
error and claims no observable state after fatal abort. Explicit primitive sites
are illustrative, not a complete census of Rust allocation calls. Push at the
abstract host-index maximum also has a fatal capacity outcome. Actual Vec limits
and available memory may cause earlier aborts. Completed `Continue`, `None`, and
Laser `Trap` theorems are conditional on host execution reaching those outcomes.
They do not assert total successful execution for physically unrealizable arrays.
The compressed semantic artifact explicitly records possible fatal resource
outcomes at expression, statement, completed-writeback and branch-exit transitions.

[observed] [Mutating call evaluation](../../../crates/laser-pilot/src/eval/call.rs)
writes the cloned receiver back only after the primitive returns successfully.
Earlier completed pushes remain in the output place when a later numeric check
traps; there is no whole-function rollback. Entry ownership/validity premises
exclude writeback access conflicts. Heap snapshots after a Laser trap record
state for the experiment; they do not imply resumption of a damaged Laser domain.

[inferred] Subject to those entry, primitive, source-correspondence, and solver
assumptions, the seven selected goal statements are:

| Goal | Universal claim |
| --- | --- |
| G01 | Every i64 encodes as exact tag `2` plus eight big-endian bytes of its sign-biased representation, with all source numeric checks satisfied. |
| G02 | Every eight-byte payload has safe actual accumulator intermediates on the normal cursor/length domain, and a completed decoder appends its exact signed value. |
| G03 | The complete selected encoder/decoder composition recovers every i64 at every successful representable absolute cursor, advancing eight and appending once. |
| G04 | For every i64 pair, strict signed order is equivalent to lexicographic order of the exact nine-byte branch results. |
| G05 | For all modeled host lengths and valid branch entries, a bounds trap is unreachable. Normal completion advances eight and appends the exact integer; excessive remaining length or cursor arithmetic has the actual checked overflow outcome. |
| G06 | Every normal, None and Laser-trap outcome preserves the old output prefix; normal encoder completion appends exactly the specified nine bytes. The separate capacity query classifies abstract fatal failure and audits its pre-abort model snapshot only. |
| G07 | Zero through seven bytes after tag `2` cause None with unchanged cursor/output and zero payload reads or pushes, without a Laser trap. |

[observed] Prefix preservation uses an arbitrary free index within the old
prefix. The solver proves the property for every such index; it does not enumerate
prefix elements or impose a finite sample size. Nonvacuity queries separately
find entries for normal, truncated, excessive-length, and high-cursor domains.

[observed] The explicit capacity terminal stores a ghost snapshot taken before
the failed push (`fatal = constrain(done, !can_append)`), not an observable
post-abort runtime state. Capacity-domain length, push-count and frame queries
are internal facts about that abstract pre-abort checkpoint. They do not assert
that a real process survives fatal allocation failure, that its heap can be
inspected afterward, or that the maximum-sized buffer can physically exist.
Only Continue/None/Laser-trap states carry observable frame guarantees. This
distinction also applies to the saved report's phrase “modeled completed
outcome”; it is not a claim of program completion after HostAbort.
G05 also proves the complete input array and length unchanged on every completed
modeled outcome. Generic fatal resource termination has no observable postcondition.

[observed] This is a complete selected-branch claim, not a proof of the outer
variable-length traversal, other enum/tag arms, UTF-8 handling, all Rust evaluator
paths, arbitrary heap aliases, or eventual resource availability. Differential
Pilot fixtures and source mutation controls can reveal correspondence errors;
their success is testing evidence rather than a proof of correspondence.
