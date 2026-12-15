# Frame experiments

The primary baseline times 2,000 copies, orders, deduplications and
full result checks of two ascending 500-index runs overlapping by 250.
Alternate arm order and keep the first pair cold. See bench.csv.
The K specialization uses in-place heap sort for unordered u32 targets.
The stable key and permutation scratch in game/data serves arbitrary
types. Equal target indices have no separate identity. The Rust arm
uses the actual shared sort and reusable scratch. Both reuse a Vec of
1,000 u32s. K uses no extra heap. The initial paired process peaked
at 2,304 KiB on Linux. Compiler, allocator and boundary effects are
combined and shared machine noise is uncontrolled. No parity claim.

The first harness link failed with E0463 for exact_game_core because
Cargo put dependencies below build directories. The harness now reads
artifact locations from Cargo JSON. A piped diagnostic also hit a broken
pipe when head exited. The recorded checks capture full output.

## Committing frame state

The K specialization joins Reads' recorder and Looks' immutable
transaction. Game values are u64 words. Interning uses one claim per
declaration. The pool rejects counter or generation exhaustion before
reuse. Aborting walks accepted claims in reverse. Retirement consumes a
claim before dropping its reference. The scope bank changes only after
Looks accepts the whole publication. Compared seven frames at a shared
global call site and exercised withdrawal, duplicate declaration,
cancellation and log exhaustion. The representative test checks live
claim multiplicity after retirement. The initial wasm test gate failed
on gc_frames_world with 1,081 of 1,458 sites approved. Moving the
attempt into gc_frames_step let the same tests pass. No compiler edits.

The relation of reads to scopes is a compact table searched linearly.
The large Rust cost tests still use the host's ordered index. Frozen
types with nested flags and spans require the planned join. The shared
column specialization uses the real Reads column recorder and a checked
sum. A generic Rust callback still needs its host result storage.

## Test boundary and counterexamples

The unmodified core tests and Drift use a scratch overlay. The frame
adapter forwards scope validation, wake and retry decisions, fault
bits, saturation, declaration retention, duplicate checks, sorted
target selection and the fold action. The full K frame transaction
runs separately on recorded values. No runtime move of a Rust Box,
Rc, loan, closure or destructor across the K boundary is assumed.

Kmutate ran with seed 1 and three edits per file. The first ordering
attempt was interrupted. In the completed six-file sample, seven
changes survived. The replay now observes the decision to sort even
when the output order is equal, selects a strict subset of membership,
starts a turn with an empty prior bank, distinguishes rows sharing
a column, checks that a failed prepare cannot allocate and checks both
release capacity and a real staged deadline. The retained edits include
two additional faults in heap child choice and deduplication.
