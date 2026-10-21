# Revision-query contract surrogate

[inferred] This bounded experiment exercises the contracts proposed by
[LLP 0003.043](../../../llp/0003.043-developer-tools.research.md),
[revisioned queries](../../../llp/0001.003-fire-toolchain.spec.md#23-queries),
[cache keys](../../../llp/0001.003-fire-toolchain.spec.md#41-units-and-keys), and
[cooperative cancellation](../../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation).
It is Python host code, not Laser implementation or evidence of Laser efficiency,
parser quality, checker enforcement, or rust-analyzer feature parity.

From this directory, with Python 3.9 or newer and no packages:

```sh
python3 run.py --output raw.json
```

From the repository root:

```sh
python3 experiments/0001.015-workload-contracts/revisions/run.py --output experiments/0001.015-workload-contracts/revisions/raw.json
```

The runner byte-compiles `model.py` into ignored `build/`, runs one candidate
and four deliberate bugs sequentially, and writes observations including process
PIDs, commands, source hashes, Python/host/load, build and process wall times.
Each child has a 30-second deadline. On timeout or exception the runner kills
only its launched child PID and reaps it; timeout/process errors are recorded
and cannot count as control detection. `--child-timeout-seconds` can lower the
deadline (for example, `0.000001` exercises timeout reporting and cleanup).
It exits nonzero if the candidate fails, any bug lacks an oracle counterexample,
or fixture identities differ. A broken child exits 1 as expected; crashes alone
do not count as detecting a control. There are no downloads or child generators.

Inputs are explicit frozen declaration/import summaries and owned body bytes;
there is **no parser**. The initial fixture has exactly 1,000 modules arranged
as 100 independent chains of 10. One root also imports absent `future`, whose
later creation adds module 1,001. Generated inputs include explicit producer
identity (a synthetic tool/arguments/environment token), captured output bytes,
and a completion/failure flag. This models generator capture; it does not run
or isolate a real executable. Whole snapshots copy a 1,000-entry map while
sharing immutable module summaries; this deliberate cost is reported in items.

The candidate memoizes each root's transitive declaration facts and diagnostics.
Its recorded read stamps include imports, declarations, invalid/generation
state, producer identity, and negative lookups. Body bytes do not affect this
declaration-only query. Stamps compare complete immutable tuples rather than
trusting timestamps or hash collisions. Reusing an answer still walks its saved
read stamps: counts of reused nodes are not claims of constant-time reuse.

The independent oracle starts fresh for each root and snapshot, performs BFS
over the input map, and checks cycles with Kahn elimination. It never reads the
candidate memo or dependency stamps. Both implementations necessarily share
the documented meaning of a summary: invalid or failed generated modules emit
diagnostics and expose no own facts/imports; missing modules emit diagnostics;
valid modules contribute declarations plus producer provenance. Cycles produce
a reachable-cycle diagnostic while preserving discovered valid declarations.

Every edit compares all currently present roots with that fresh oracle. JSON
contains expected/actual answer digests and concrete missing/extra facts for
failures. Cases cover cold/first answer, body-only reuse, exact interface fanout,
missing creation, deletion/recreation, generator identity with unchanged output,
captured output and external-buffer mutation, generation failure/recovery,
edit/undo with new revision, cycles, invalid input with unrelated facts, and
20 repeated body edits. The retained old snapshot must remain immutable.

Cancellation at checkpoint 4 interrupts dependency discovery after three reads.
The cancelled query must publish no memo; recovery is checked against the
fresh oracle at the same revision. For stale completion, a real worker thread
computes an old result and blocks on an Event; the main thread advances the
snapshot and publishes new answers, then releases and joins the worker. No
sleep controls ordering. The old response must be rejected and its snapshot
released after retirement. A second schedule edits and undoes before releasing
the worker: restored values cannot legitimize an old generation. The cancelled
index is advanced after recovery, checking that its prior snapshot is released.
Discovery uses explicit typed cancellation; Python
threading/synchronization does not establish Laser's proposed thread semantics.

Controls use identical inputs and schedules:

| Deliberate bug | Oracle counterexample |
| --- | --- |
| Omit negative dependencies | `m0019` retains missing `future` after creation |
| Accept stale completion | old `m0079` response overwrites a newer revision |
| Publish cancelled prefix | recovery reuses incomplete `m0069` facts |
| Omit generator identity | `m0999` retains old producer provenance |

Counts include recomputed/reused root answers, cancellation checkpoints, memo
nodes, saved dependency edges, retained memo facts, live snapshots, snapshot-map
items, and distinct retained module summaries. These are exact structure counts,
**not heap-byte measurements**. Snapshot tracking uses weak references and
each model child disables cyclic GC before running, recording that setting in
JSON. Retention assertions therefore cannot depend on incidental cycle
collection. Retention during a pinned worker and after join is recorded
explicitly. Timings use monotonic clocks;
Python startup, first query, each candidate/oracle batch, bytecode build, and
whole process execution are descriptive observations, with no latency threshold
or Laser performance conclusion. There is no allocator instrumentation, native
build comparison, real filesystem watching, arbitrary graph fuzzing, parallel
memo validation, or production cache eviction policy.

[observed] The [first Hetzner run](../raw/hetzner-1/revisions.json), using
Python 3.12.3, had zero candidate oracle mismatches but failed the cancellation
snapshot-release invariant: after both owners advanced, two snapshots and 2,002
map entries remained. The earlier Python 3.9 smoke passed because incidental
cyclic collection hid the defect. Inspection with cyclic GC disabled reproduced
retention after a single successful query too: the nested recursive `discover`
function's closure included a cell pointing back to itself and a cell owning
the observed snapshot. The function/cell cycle kept the snapshot and its map
alive after query completion, independently of memo publication.

[observed] The repair uses an iterative DFS with explicit enter/exit stack
entries, preserving import visitation order and checkpoint placement. Its
temporary stack and sets contain no back-reference to the traversal or its
frame, so completion/cancellation releases the captured snapshot through normal
reference removal. No collection call, delay, or relaxed retention assertion
was added. The same 44-case suite and all four controls now run with cyclic GC
disabled; successful, cancelled, and stale-worker paths retain one current
snapshot after the last intentional owner releases an old one. The failed run
is preserved as evidence rather than replaced.
