# Replaying callers of checked loops

[LLP 0049.017.013](../../../../llp/0049.017.013-checking-callers.research.md)
asks what verification can survive a helper boundary. Use this directory
for development on Darwin Arm64. Only the leaves go through the normal
machine-entry selection path.

Use the [entry prerequisites](../README.md), the pinned Lean toolchain,
Python 3 with `blake3`, Rust and `nm`. From the repository root run

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot -p laser-syntax
cd examples/crossing/entry
python3 -B flow/trial.py balance recover --orders 3 --scale
python3 -B flow/trial.py recover balance --alternate
python3 flow_results.py
```

Each trial prints its own fresh temporary directory on the first line.
Keep both until measurements finish. The last command summarizes the
recorded [pairs](times.csv). To repeat timing, give `flow_results.py`
the two directories in that order and redirect stdout to a new CSV.
Every binary runs correctness before the driver succeeds. Run the
comparisons on an otherwise idle machine.

## Read an example

Compare [Balance](../loops/balance.lsrk) with [its plan](../loops/balance.flow).
The first instruction names the entry. A `call` gives the result, helper,
edited buffer, argument and continuation. A `branch` lists the destination
for zero first. A `copy` binds a word. A `return` ends a path. The plan
may put blocks in any order after entry. The numbered temporary names
correspond to checked K locals. Run the extracted `project` binary on
the source to see the names. [Recover](../loops/recover.lsrk) changes
arity, import set and control flow in [its plan](../loops/recover.flow).

1. [Project](project.rs) reads the K IR. [Graph](graph.py) matches
   successors, rejects dead blocks and checks that words are defined
   on every incoming edge. The two readers and these checks are trusted.
2. Select [Brighten](../loops/retain.lsrm) with a grant for its first
   edit pass and [Sweep](../loops/sweep.lsrm) with exact ordering. The
   alternative uses [another address calculation](../loops/brighten.lsrm)
   and [wider unrolling](../loops/deep.lsrm). Each image also includes
   the other helper for the wrong-dispatch test, even if the K caller
   imports only one.
3. [Proofs](proofs.py) packages the compiler's generated proof text as
   fresh modules. [Flow](Flow.lean) proves agreement of the encoded graphs
   from the leaf summaries. Check literal words, clobbers, view and length,
   mode, granted pass, source interpretation, decoded implementation and
   expected axioms. Only calls in the closed import set are allowed.
   Each leaf sees one exclusive, initialized slice and a disjoint return
   slot. Logical regions are separate. The physical caller must provide
   disjoint live storage. Granting a read ahead never exchanges two calls.
4. [Emit](emit.py) generates the graph dispatchers. The [client](client.rs)
   checks Pilot, both graphs, all edited cells, guards, status, traces,
   Rust controls and wrong-target discrimination. Demand each leaf again
   against the linked image. Inspect direct targets of the timed K path.
   This checks the destination set. A permutation can preserve that set.
   Neither the Rust bridge nor the calling convention is proved.

The harness targets two slices followed by seed and optional mode.
It uses a fixed catalog of two editing helpers. The more general graph
lemma assumes a total initial word map, arbitrary per-call high inputs
and total memory maps with original extents. It proves the two models
agree including histories. It trusts the compiler's portable translation,
the module packaging and the physical memory interpretation. A generated
client or a graph proof never grants authority to select a caller.

## Measurements

Sizes 0, 257, 4096 and 16777216 mean 4,048 mixed pairs of 0–21 and
0–22 words, 320 pairs of 257 and 256, 20 pairs of 4,096 and 4,095, and
one pair of 16,777,216 and 16,777,215. The shuffled mixed batch crosses
all 22 × 23 length pairs with both modes and four repetitions. One
repetition uses all-zero storage and seed, the others have nonzero
seeds. Fixed batches balance modes by record and round. Recover ignores
mode. Each trial resets storage outside
the timer and checks both complete arrays and the return sum afterwards.
Use one warmup and 21 paired shuffled rounds per size and placement.
`k` and `again` time the same client. `abi` uses separately compiled Rust
leaves with the same status and output convention. `inline` uses Rust
leaves through the same graph. `native` uses a hand-written Rust caller
for [Balance](../loops/balance.rs) or [Recover](../loops/recover.rs).
`tuned` uses the direct caller with a nine-way Rust scan. The inlined
controls can omit intermediate events and checks. No shipping
implementation of these examples exists. The summary prints K batch
nanoseconds and the median of paired elapsed ratios (K divided by
each control, lower favors K) with order statistics 6 and 16. Treat placements separately. The alternative has one placement.
