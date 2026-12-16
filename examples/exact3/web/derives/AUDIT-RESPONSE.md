# Web derives audit response

The independent audit reproduced the credited behaviors and found gaps in
the checks. Its extra inputs agreed with the original code. The wrong
answers below came from deliberately changed K. The production algorithms
in these nine K files are unchanged.

## F1 · Reproduce the joined build

I reproduced the snapshot assertion at the integration revision. The
group now vendors base text from snapshot 007. [The join](oracle/join.py)
reads the expressions source order and compares the imported base files
by content with the latest snapshot. It no longer executes the peer's
snapshot-specific assertion. It also stages the active walk and facts
payload functions used by the linked tests. No sibling file changes.
[The driver](check.sh) resolves its own directory and scratch directory,
takes the tools and trees from the environment, and needs no Rust source
in K-only mode. The joined builds run on native and wasm32.

## F2 · Input order

The [Rust oracle](oracle/audit.rs) sorts and deduplicates spans with
a BTreeSet. The audit's three strings, including the empty string,
capital dotted I and trailing tab, must yield indices 1, 0, 2. The
output starts poisoned, so a missing shift cannot reuse a zero.
The replay includes duplicates and nonadjacent insertions. The
[generator](oracle/generated.rs) varies lengths, order and duplicates.
The negative replay disables the insertion loop. The exact input also
runs on [wasm](oracle/audit.mjs).

## F3 · Resource fields and graph value edges

The pinned Rust helper supplies version, pending, failed and failure
answers, including opcodes 43 and 44. The [graph fixtures](oracle/graph.rs)
separate a seeded frame from a clean vertex and an outer capture in both
walks. The negative replays drop the pending branch and force each
outcome of the frame choice. [Graph tests](oracle/edges.mjs) also cover
stack underflow, cycles, jumps, short circuits, callbacks, sends,
stores, operand arities and the distinction between control and data.

## F4 · Classification of non-string values

The input with kind 1, row [0, 2, 0, 0], empty text and credential 0
must return site 0 and set its mask byte. A strict greater-than test
fails this replay. Prop 3, select elements, credential mode and
multiple sites have separate cases. The linked adapter now feeds the
live finite alternatives to K. [Table tests](oracle/tables.mjs) cover
each kind and property in both modes. A direct private helper test in
[bounds.lsrk](oracle/bounds.lsrk) also checks ASCII Z, which is absent
from the private keywords and therefore invisible in the public test.

## F5 · Mutation checks and refusal paths

The ordinary command keeps seed 1 with three edits and adds seed 11
with 25 edits per core file. For each copy, [the driver](oracle/mutate.py)
starts with wasm, then exercises an instrumented refusal image. Copies
that still pass must also pass laser test on all three arms and the
Rust harvest, including the generators. The unchanged baseline runs
through these stages. Only that baseline can reuse a success within
the same run. The driver checks accepted edits by SHA-256 against
[the explanations](mutation-survivors.tsv). Repeated operators on one
line have distinct columns and file hashes.

The [refusal image](oracle/refusal.py) makes individual arena pushes
and graph edge insertions fail before they modify state. Tests pair
these with normal calls. [Private graph probes](oracle/private_graph.lsrk)
check invalid edges and closure. [Hook probes](oracle/private_hooks.lsrk)
remove the next required anchor in each prefix and check the exact
failure number. All 64 allowed flag combinations also have to produce
a positive helper size below 4096. These are tests of the private
operations. Real exhaustion of host memory is outside this experiment.

The [isolated replay](oracle/k-replay.json) ran with neither RUST_TREE
nor LANE_ROOT set. It passed 692 cases on each arm, 18 negative
controls and 65 refusal-image calls. Both standalone and joined wasm
made 13,190 ordinary calls. All 34 individual skips in the core failed
a check. The joined probes detected both omission and replacement of
all six new answers. The full driver started before the last graph
and hook probes landed. Its initial replay therefore records the
earlier call counts. No production source changed between those runs.


### What each run proved

* [Routine check](mutation-results.tsv) rejected 250 of 252 edits.
  The two equivalent edits change the lower bound on pending storage
  and the final guard in decimal conversion. With only three words
  there is no room for even one required bucket. All u32 digits have
  already been written by the tenth iteration.
* [Core sweep](mutation-sweep.tsv) enumerated every edit kmutate
  offered for the nine unchanged production files at seed 11. The
  first development wasm build and replay rejected 2,906 of 4,042
  edits. It used 644 vectors and the audit probes. I retained that
  result for each edit. A rejection here means the command failed,
  which can include a build error. It does not identify the cause.
  I replayed all 1,136 accepted edits against additional tests. Those
  rejected 1,094 more. One of these changes the cursor increment in
  selection.lsrk to zero. When the required key is larger than the
  first reached key the loop cannot advance. Its exact edit timed
  out after 20 seconds. The [rechecker](oracle/triage.py) flags any
  other timeout for inspection. I classified the remaining 42 edits
  individually in the equivalence table. [The manifest](mutation-sweep.json)
  records hashes of the production sources, initial tests and final
  tests. Rechecks were incremental as cases were added. Only the
  routine sample used the full release command with Rust generators.
* [Shared sources](oracle/sweeps/shared.json) use the actual shared
  modules in a separate wasm check. The final sweeps rejected 43 of
  43 resource edits, 105 of 105 visit edits and 97 of 97 child edits.
  Width changes that escaped the first attempt now fail on longer
  input tables. The six new entries also have omission and answer
  replacement tests.

These are finite fault sets. Neither an accepted edit nor a failed
command establishes correctness for arbitrary programs. The three
Rust source rows still need the owners listed in [NOTES.md](NOTES.md).
