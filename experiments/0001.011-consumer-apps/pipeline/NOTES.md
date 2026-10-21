# Bounded ranking and join probe

[observed] `source-pin.json` records the SHA-256 of the inspected Interview
working-tree `src/project.ts` and exact relevant source lines. This is a
handwritten **one-question numeric subset**, not a copy of `project()`, a port
of Interview, or an implementation of Laser. Interview was read only.

[inferred] The subset preserves these contracts for bounded integer inputs:

- Suppress a sample answer with a nonzero provider when any real answer from
  that provider exists. Provider zero represents the absent/empty provider.
- Rank by score descending (missing score zero), then creation ascending, then
  original answer position. Comments sort by creation ascending with input
  order retained for ties.
- Attach the first matching personal vote (missing zero). Attach public
  upvotes in input order after joining their people; missing people and zero
  names are excluded, matching the source's truthiness filter. Duplicate
  upvotes remain duplicated. Scores and people use last-row-wins Map semantics.
- Output answer ID, score, personal vote, ordered comment ID/payload pairs,
  and ordered numeric voter names. Text, people presentation, UI, dates,
  multiple questions, network, persistence, and provider jobs are omitted.

[inferred] The bounded domain has unique answer and comment IDs, numeric
provider IDs, boolean 0/1 sample flags, and finite safe integers. IDs can be
sparse up to 10^12; scores/payloads can be negative. This does not test string
IDs, Unicode, coercion of arbitrary `Row` values, NaN, overflow, or malicious
wire input. The runner generates valid inputs; its protocol is not a public
validator. Rust uses i64, TypeScript uses number. All generated arithmetic
stays exactly representable in both.

Run on the assigned existing fleet toolchain:

```sh
python3 pipeline/run.py --out /absolute/fresh/result-directory --rustc /home/ccheever/.cargo/bin/rustc
```

[observed] No dependencies or installations are needed. Node 24 executes the
TypeScript through built-in type stripping; this lane does not run a separate
TypeScript type checker. Rust is compiled with edition 2021, optimization 3,
generic target CPU, no debug info, and std only. Exact versions, flags, source
hashes, binary hash, host load, subprocess commands, PIDs, exits, stderr, and
raw nanosecond samples are retained. `--node` accepts an existing executable.
`--fixtures empty,adversarial` selects the tiny local correctness check;
the full measured run uses the default four fixtures. Output directories must
be fresh, preserving previous evidence. The parent owns fleet execution and
the repository check; this lane performs no remote or git operations.

[inferred] The ordinary fixture contains 100 answers and 500 comments; stress
contains 10,000 answers and 50,000 comments. Both also contain roughly two
upvotes and one personal vote per answer, missing scores/people, orphan
relations, absent providers, suppressed samples, and ties. Adversarial covers
first vote wins, last people value wins, duplicate voters, comment ties,
answer ties, absent provider samples, sample-only providers, and sparse IDs.
The direct arm retains the source's per-answer full relation scans; its
stress work is intentionally substantial, finite, and included in the result.

[observed] Input is whitespace-separated integers: six counts for answers,
comments, votes, upvotes, people, scores; then corresponding rows. Answer rows
are `id provider sample created`; comments `id answer created payload`;
remaining rows are two integers (answer/direction, answer/person, person/name,
answer/score). Output starts with an answer count, then one row per answer:
`id score vote commentCount [commentId payload]... voterCount [name]...`.
No arm generates its own input.

[observed] Python's independent reference uses relation scans and explicit
ordinal sort keys. A hand-authored adversarial expected output checks its
semantic assumptions. Every arm's complete final output from every cold or
warm batch is compared byte-for-byte against that reference. Hashes summarize
the evidence afterward; hashes never replace the full comparison. Separate
broken visibility and reversed-creation-order controls must differ from the
independent expected output. Small input/output files are retained; larger
fixtures are reproducible from the pinned generator plus hash manifests.
Independent invocation failures are collected while other arms and fixtures
continue. `failures.json` summarizes them; numbered actual/expected witness
files preserve each failure without overwriting earlier evidence. Any
collected failure makes the final runner exit nonzero. Compilation failure
leaves TypeScript arms runnable and marks Rust invocations unavailable.

[observed] Each arm has one separately labeled cold subprocess invocation per
fixture and three fresh subprocess batches. Each batch runs three untimed
warmups, then ten timed iterations by default: 30 measured iterations
per fixture/arm. Batch order rotates through all three positions; fixture index changes
the starting rotation. Each arm occupies each position once per fixture.
The original run reversed order, leaving indexed TS always in the middle;
independent review prompted this correction before a separate follow-up run. Samples remain grouped by batch/PID in raw data.
Arms run sequentially. More samples must be divisible by three and at least 30.
These are **short-warmup exploratory** measurements, not established steady
state; three warmups do not establish a stable JIT tier or garbage collection
regime. The `warm-kernel` phase name identifies samples taken after those
warmups only.

[observed] The kernel timer includes score/people/provider indexes, relation
indexes in both indexed arms, ranking, joins, and nested output creation on
every call. Inputs are decoded once per subprocess. All relation indexes are
rebuilt every iteration. Rust observes results through `black_box`; TypeScript
observes output lengths and serializes the final result. Previous Rust output
release occurs outside the next timer; JavaScript garbage collection remains
runtime-managed and can appear in measured samples. There are no memory or
allocation measurements.

[observed] `samples_ns` and summary median/p95/p99/min/max fields are the
individual **kernel-only** intervals. A second `cycle_ns` timer measures the
complete measured loop, including output replacement, previous-output Rust
reclamation, observation, timer bookkeeping, and any JavaScript collection
that occurs within it. Raw `cycle_ns_per_sample`, its three batch values in
the summary, and `cycle_median_ns_per_sample` retain this broader observation.
The final output remains live for correctness serialization in both arms.
Cycle timing includes observed reclamation, not all eventually deferred
JavaScript collection; no forced-GC equivalence or equal memory costs are
claimed. Differences between kernel-only and cycle observations must remain
visible when comparing native and JavaScript results.

[observed] Decode timing excludes stdin reading. Final output text serialization
is timed separately inside each subprocess. Python fixture serialization and
oracle times are also separate. Cold subprocess elapsed includes process
launch, input transport/read, decode, one kernel call, serialization, stdout
transport/read, and runner process logging overhead. It is **not an FFI or
in-process boundary measurement**; its Node module loading/type stripping costs
are part of cold invocation. Warm subprocess totals are retained separately
from kernel samples. CPU caches, host contention, JIT tiers, timer granularity,
GC, and allocator effects are uncontrolled; tiny timings can round to zero.

[inferred] Summary p95/p99 are nearest-rank observations from a small sample,
not significance tests. These measurements distinguish algorithm choice from
the particular native implementation. They establish no whole-app speedup,
Laser performance, human/agent productivity, or production recommendation.

[observed] Local correctness-only check on 2026-10-21 passed empty/adversarial,
30 samples per arm, full-output checks, and both broken controls with Node
24.21.0, Rust 1.94.0, Python 3.9.6, before the batch-cycle/failure-collection
instrumentation update. That update awaits the parent's full measured run.
An initial attempt stopped on a PID equality
assertion because Volta uses a launcher PID; the corrected runner retains both
launcher and kernel PIDs. Local timing data are not the fleet measurements.
