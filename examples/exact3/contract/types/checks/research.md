# Command, view and type checks in Laser K

**Type** Research
**Status** Experimental
**Date** 2026-12-15

Keep shipping Rust. The lane excludes reviewers, so Astra 6.3,
Fable and Neon remain open. No independent panel or parity result
is claimed.

## Ordering and ownership

An output from a host command is usually an empty success. Its other
outputs are important. A malformed picker can fail at the call before
any expression is typed. A bad option can fail at the named argument
or its inner value. An invalid MIDI number can be diagnosed before an
earlier byte is interpreted as a status. A computed byte anywhere in
the list defers literal checks for the whole packet. A loop that
interleaves number and packet validation changes observable errors.

The K command checker sees the raw expression shapes, literal bits
and source-order indices. It asks for one inferred type at a time.
The caller retains sibling inference errors, so a command refusal
cannot hide a prior error from inference. The first replay with
prefilled answers alone missed a mutant that skipped an inference
request. Direct Wasm execution now withholds replies and supplies
them on demand as well. Separate probes hold the request order,
workspace boundaries and provider selection fixed. The scratch
installer replaces checks.rs and all six source modules under checks.
It keeps the original list-maximum tests at the original path.

Cycle detection retains a linear-probing name index at half occupancy,
a state and next-edge cursor for each node, and a path of at most the
node count. That costs five u32 words per declaration, excluding the
borrowed names and edges and any diagnostic. Later duplicate names
replace earlier indices, as they do in the reference ordered map.
Keeping completed nodes across roots avoids repeating shared work.
A function error includes the path from the root. A shape error starts
at the active target. A resolver error belongs to the reached field
and takes priority at the point of traversal. K walks iteratively.
Borrowing every expression visit, including non-calls, costs more
space than indexing just the call edges.

Region providers already have a shared Scope representation. The
walker asks for regions and then visits the applicable branches in
order. A missing option scope skips both arms during ownership
collection. A view check can still visit the none arm. Completion is
the conjunction of every visited child result. A failure in one
child cannot prevent visiting later siblings. Initializers use the
settled derive, resource and mutation frame, then a growing frame of
props, injects and prior slots. Only region frames from the owning
scope enter the initializer. A skipped region defers resolution.
An absent region after a complete traversal is a hard error. Earlier
state changes remain published. Independent siblings can settle
after a failed initializer while the first failure waits for return.

## Providers

The standalone graph selects complete declarations from the
unchanged syntax spelling and vocabulary snapshots, Plan haptic and
whitespace helpers, base text and decimal output, the number crate's
CSS percentage grammar, lead edit distance and algebra type unification.
The joined graph shares their definitions. The Rust host vocabulary
and haptic table are inputs to their respective provider ports.
The local helpers handle source selectors, the shape and function
index, a three-place nearest-sound list, numbered diagnostics, and
the translation of type and visit requests to private ABI words.
A Rust helper supplies expression and type rows, maps span selectors
and executes calls to the existing Scope, Sink and inference APIs.
The generator includes only UTF-8 representable by Rust str. Every
MIDI byte, invalid status and out-of-range number can be represented
at the actual API boundary. One-edit haptic neighborhoods were
enumerated over ASCII with insertion, deletion, substitution and
adjacent transposition. The pinned roster has no overlap.

## Ergonomics and syntax

Explicit edit loans work well for the traversal and the fixed list
of three sound indices. Slice rebinding is rejected even when both
choices are static byte strings. Passing a selected message to a
helper keeps the lifetime visible. The repeated named arguments
are useful on ambiguous calls with two site indices. Error writers
frequently need a longer argument list than the predicate they serve.
Static byte-string escapes for non-ASCII punctuation make exact
diagnostics hard to review. The direct text and byte comparisons
are important for those literals.

### Sub-RFC for immutable choices of static slices

Try an expression that selects one of two immutable byte literals
and binds the result once. Both branches must refer to static data.
A branch borrowing stack or editable memory is outside the initial
experiment. The ordinary lifetime and edit restrictions still apply.
Lower to a pointer and length selection with no copying. Compare
against the two-helper picker and observe implementations. Reject
stack escape and mixed mutable results at compile time. Test either
empty branch, multibyte text, both constant and runtime predicates
and equal pointers with different lengths. Measure native and Wasm
code size, residual checks and time before proposing a new spelling.
This port uses the current helper spelling.

## Performance questions

The Rust section comparison uses the same private command API on
both arms and includes error allocation and destruction. The full
checker comparison includes the public shipping implementation.
MIDI alone cannot bound the cost of wide graphs or deeply nested
regions. The FFI path currently projects every child up front,
creates temporary buffers on each answer, and may scan the prefix
again on retry. In particular a call with many independently typed
options or a wide surface can take quadratic time in the adapter.
Consider a retained cursor per borrowed expression, an interned
command id and reusable scratch in the integrated profiling pass.
Do not hoist calls across earlier refusals, cache a type under a
different scope, or retain syntax past its owner's lifetime.
Measure cold and repeated commands separately. Include malformed
inputs and compare the distributions of reply counts and allocated
bytes alongside time. Any improvement needs the same error order,
source locations, owner publication and differential checks.

## Mutation method

The tooling samples one independent change per kmutate copy.
The directed list has a separate fault in every static usage
string even when a mutator ignores quoted literals. Rebuilding
the entire number and text libraries for each single edit is
expensive on a shared machine. The batch runner keeps each changed
declaration and its callers under a unique name and shares only the
unchanged callees. It checks for unrenamed calls to an edited unit,
unchanged exported signatures and an affected external entry.
The original exports must pass in every batch binary. Each variant
starts in its own Wasm instance with a fresh memory, the same input
vectors and only its own replacements. A compilation failure, missing
export, trap or timeout cannot count as a rejected directed fault.
A recorded rejection requires the comparison to fail on a vector.

The [independent audit](oracle/mutation-audit.tsv) sampled 40
edits in each of 19 files. Each unchanged copy passed. Of 760
changes, 744 failed after adding probes for survivors, seven hit
the eight-second Wasm timeout and nine were equivalent under the
documented [provider contracts](mutation-survivors.tsv). The seven
timeouts were in argument handling, MIDI, cycle walks and value
traversal. They are separate from rejected comparisons. The
twentieth file consists of static diagnostic strings. All eleven
suffix edits failed, independently of the prefix edits in the
directed list.

## Timing and allocation method

Both implementations check the same three-byte MIDI list in a
prebuilt scope. The rejection case replaces the last byte with
256. The shipping checker workload uses a parsed component with
16 actions and 32 text children. Each arm includes the whole
checker and result disposal. Each set rotates optimized Rust,
a second invocation of the same Rust function and the K adapter
through all three positions. After three warmups the runner
keeps 21 paired batches. It bootstraps the median percentage
change with 10,000 resamples. A separate allocation build counts
requests, including reallocations. It does not measure peak RSS.

The [raw samples](oracle/bench.txt) use 9d7587d8 and rustc
1.100.1. Times are marginal medians per invocation. The change
column uses ratios within pairs. Costs are per invocation.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| midi | 170.2 | 1,731.1 | +1221.34% | +813.55 to +2500.09% | 128 / 4 | 2,344 / 19 |
| reject | 332.7 | 2,278.5 | +595.23% | +574.98 to +611.33% | 653 / 8 | 3,368 / 21 |
| checker-commands | 35,216.2 | 60,405.0 | +71.91% | +69.19 to +84.89% | 101,540 / 1,200 | 160,664 / 1,568 |

Even the Rust controls shifted by −1.41%, −0.92% and −0.78%.
The wide interval on successful sends and large spikes across
arms limit precision. All three paired intervals exclude parity
by substantial margins. The success case adds 15 allocations and
2,216 bytes per check. Start the separate profiling pass by
measuring the repeated argument projection and reply buffers.
The integrated baseline is in the [parent study](../research.md).
Rust stays in production.
