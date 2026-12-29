# One ordinary record observer

This is the opt-in research experiment of LLP 0068.035. It compares a retained
ordinary object symbol with independently interpreted source syntax and record
layout. It changes no compiler, prover, public exports, emitter or default
build. The previous affine and bit-function judges retain their restrictions.

On an ARM64 Mac, from the repository root:

```sh
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/test_records.py
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/record_measure.py
LASER_CACHE=$(mktemp -d) python3 -B r/laser.py build one/json/tuned/json.lsr --target arm64-macos -o /tmp/json.o
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/records.py one/json/tuned/json.lsr /tmp/json.o json_root
```

The CLI returns 0 for equivalent, 1 for different and 2 for inconclusive.
Unknown reachable behavior and resource exhaustion never mean equivalent.
The image is an ordinary optimized ARM64 Mach-O object, not a test-exposed
inline body. Object bytes are read from the exact named symbol interval;
`nm` independently confirms the retained public symbol. No disassembly or
private consumer source is needed in the committed evidence.

[Observed] The JSON module has twelve original public roots. All twelve
are retained in the ordinary object. The source fragment admits one,
`json_root`; the other eleven are inconclusive. That symbol has ten words.
Seven words are reachable for the admitted ABI: two fixed-offset 32-bit data
loads from the original argument base, a branch on the loaded length, two
returning data paths, a constant and the entry null guard. The three words
in the null-only failure block are excluded, including an unresolved call
relocation. The null path is **excluded by precondition**, not verified.
Flag-based branches and conditional select are not applicable to this result.

The explicit entry ABI supplies one live, non-null, naturally aligned,
readable record of the independently calculated extent, without address wrap.
It supplies a valid unchanged return address and ordinary instruction fetch.
Memory is stable throughout the call: no concurrent mutation, faults, device
semantics, volatile effects or asynchronous exceptions. These are caller and
environment assumptions, not proved properties of arbitrary callers.

The model treats each byte of that readable representation as arbitrary.
It does not assume record contents, list lengths, capacities, padding or
pointer values are zero. This overapproximates valid typed records. A positive
comparison consequently covers every valid record within the ABI. A model
mismatch is a representation-level counterexample; logical record invariants
would need separate consideration for new targets. The supplied semantic
mutations have explicit realizable counterexamples. Native positive tests use
records produced and cleaned up by the existing JSON public API.

The source reader uses the existing front end for parsing, name resolution
and type checking. It independently interprets one public `u32`/`u64` return,
fixed scalar fields, list-header lengths, literal constants and a ternary
controlled by a scalar field compared with zero. The argument must be one
read-only record using the pointer ABI. Natural record layout is calculated
from typed field order, scalar alignment and the explicitly pinned native
list header: pointer, 32-bit length, 32-bit capacity. Packed fixed-word
records, nested records, arbitrary source arithmetic and other constructs
are unsupported in this trial.

The public C owner is opaque. A native header probe checks its size and
alignment. A separate native probe measures the ordinary generated C's type
size, alignment and the offsets used by the source model. Neither probe
supplies offsets to the symbolic source interpreter; neither generated
function expressions nor selected machine offsets define source semantics.
The observed extent is 128 bytes, alignment 8; the source-used offsets are
0 and 24. This cross-check detects disagreements while retaining explicit
trust in the native C ABI, front-end field/type metadata and the model's
list-header representation. It is not a proof of the layout compiler.

The machine model admits fixed unsigned scalar loads, zero/nonzero branches,
wide constants and exact `ret x30`, with only forward in-symbol targets.
Loads must retain the original record pointer provenance, stay aligned and
within its full readable extent. Every load is checked, even if its value
does not affect the result. There is no dereference through a loaded pointer.
Each input bit has a canonical decision diagram. Returning path predicates
must be disjoint and cover all admitted states; every defined result bit
must match on its path. A `u32` result defines only w0. All reachable paths
preserve memory, SP, x18 through x30 including LR, flags and SIMD/FP state
because no admitted instruction can write them.

Narrow `u8`/`u16` returns are rejected: native optimized C callers can rely
on extension through all 32 bits of w0. Comparing only their low bits was an
unsound admission rule in the first draft. LR-dependent conditions are also
rejected because arbitrary symbolic LR includes addresses outside the valid
return-address ABI. A mismatch is recorded but no verdict is issued until
all reachable paths pass admission and coverage. Feasible path accounting
includes the current state and completed returns.

A zero predecessor predicate is established before reading a dead word or
its relocation-bearing bits. The result cannot depend on the unresolved call
displacement. Making that path reachable is inconclusive. Every reachable
relocation, call, store, stack operation, reserved-register write, flag form,
unknown word, escaping target or cycle is inconclusive. The old strict reader
still rejects any intersecting relocation; only the new path checker reads
the raw interval together with its explicit relocation ranges.

[Observed] Ten tests pass. They exercise both valid data paths through
73 parsed documents and 74 empty-state checks; a changed load also has a
native representation-level counterexample. Source conditions/fields and
actual object bytes are varied independently. Negative controls cover branch
polarity, offsets, truncation, length/capacity width confusion, saved/platform
registers, stores, pointer replacement, out-of-range reads, backward targets,
guard changes, return targets, flags and all budgets. Scratch-register
renaming, an equivalent wider return load and changed unreachable relocated
bits remain equivalent. These controls distinguish semantic differences
from harmless encoding differences. The prior thirteen leaf tests pass too.

[Observed] Review exposed the narrow-return error, premature mismatch verdict,
unconstrained LR conditions and an off-by-one path budget. Regressions now
include actual wider-load mutations of u8/u16 observers, native caller
extension controls, a mismatch plus another path's live relocation in both
traversal orders, an LR condition and a guard-free two-path function at a
one-path budget. All four admission defects are repaired in the experiment;
none established a false equivalence for the measured `u32` JSON observer.

[Observed] The `.lsr` integration was rechecked at `a48b83926d`. The ten
record tests, six bit-function tests and seven affine tests pass. The JSON
source hash and selected-symbol comparison are unchanged. The full ordinary
object now has 65,992 bytes and 378 defined symbols; all twelve public roots
remain retained and only `json_root` is admitted. Updated artifact/model
hashes and validation measurements are in `record-results.json`.

[Observed] `record-results.json` contains counts, hashes, layout cross-checks,
path/load/relocation metadata and repeated validation times. These descriptive
times on a shared host are not a paired build/runtime comparison. There are
limits of 50,000 diagram nodes, 500,000 boolean-operation visits, 1,024 words,
1,024 execution visits and 64 paths. The Python decoder and decision procedure
are trusted tested code, without a mechanized proof. Symbol boundaries,
object metadata, instruction semantics and the ABI remain trusted edges.

[Inferred] Keep the narrow read-only observer experiment and its ordinary
artifact result. Defer flags, selects, stores, loaded pointers, stack memory,
loops and broader targets. There is no general compiler, final-link or caller
ownership theorem and no basis to reconsider a production backend.
