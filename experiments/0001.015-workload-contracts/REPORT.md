# Cross-workload experiment results

[confirmed] ccheever requested these experiments and a subsequent RFC on
2026-10-20 Pacific. Recommendations for the later Laser design pass are in
[LLP 0001.015](../../llp/0001.015-cross-workload-contracts.rfc.md).

[observed] The later [capture-release and reentrant-publication follow-ups](FOLLOWUP-REPORT.md)
ran on two Hetzner hosts on 2026-10-21 UTC. They add native application-graph
reclamation and real callback/publication composition evidence. This report
continues to describe the original three probes and their original reviews.

## Method and evidence

[observed] The [plan](PLAN.md) preceded implementation. Three independent
implementation lanes produced a C++ libcurl adapter and Python models/runners.
The parent inspected the code, ran it on the existing Hetzner
`expo-build-1000` (`expose-builder-pixel`), and retained the complete observations.
All measurements are surrogate host-code observations: Laser has no compiler.

[observed] The host has an AMD EPYC 9454, 96 logical CPUs, approximately 256 GiB
RAM, Ubuntu Linux 6.8.0-142-generic, Python 3.12.3, clang 18.1.3, libcurl 8.5.0,
and ext4. The lanes ran sequentially amid other host jobs. Versions, load,
commands, source hashes, child PIDs, exits, and filesystem observations are in
[run 1 metadata](raw/hetzner-1/metadata.json). Timing is descriptive; this is not
a controlled performance comparison.

[observed] Run 1 passed lifecycle and durability but failed one index-retention
assertion. The failure is preserved in
[the original revision observations](raw/hetzner-1/revisions.json). No acceptance
threshold was relaxed. [Run 2 metadata](raw/hetzner-2/metadata.json) records the
corrected revision-only run. The unchanged lifecycle/durability source hashes
match run 1. All three candidates now pass, and all thirteen deliberate bug
variants are detected by their designated oracle.

## Lifecycle: real callbacks plus a separate host model

[observed] [Raw lifecycle evidence](raw/hetzner-1/lifecycle.json) records seven
native candidate cases and one deliberate duplicate-acceptance control. The
candidate handled exact payloads of 0, 1, 4,097, and 65,810 bytes, pause/resume,
cancel while paused, close before unpause, and close during the redelivery call.
All assertions passed with AddressSanitizer and UndefinedBehaviorSanitizer;
`-fno-sanitize-recover=all` makes reported sanitizer violations fatal.

[observed] Unpause entered the callback synchronously in the nonempty resume
cases. Closed application delivery was suppressed. The deliberate
accept-before-pause bug produced 82,194 accepted bytes for the 65,810-byte
fixture; the independent full-byte oracle detected the duplication. No write
callback was observed after detach through cleanup for this HTTP adapter.
The installed libcurl itself was not sanitizer-instrumented.

[observed] Native accounting retained a fixed 147,552-byte `Operation` across
logical close until cleanup; this includes the intentionally generous output
buffer and diagnostic copy, excluding curl and allocator internals. It does
not establish a whole-process buffer bound. The separate delayed-completion
model completed 32 cycles: 80 bytes retained after both close and cancel, zero
after drain, with a 96-byte admission limit. It refused occupied-slot reuse and
over-budget admission and rejected stale notifications on every cycle. Four
model controls detected early release/reuse, delivery after close, omitted
generation validation, and omitted retained-byte accounting.

[inferred] Keep distinct close, cancellation, and retirement contracts and
record reentry per foreign function. This probe supports those requirements
for the named cases, not a new generic asynchronous guarantee for libcurl.
The probe did not measure application-graph reachability after close; suppression
of delivery and operation-byte accounting do not establish the existing M0
requirement to detach application closures/captures at logical close.
See [lane scope and limits](lifecycle/README.md).

## Revisions: correctness passed, retention exposed a prototype defect

[observed] In run 1 the index matched the independent full-recomputation oracle
for all candidate answers, but a cancelled query's old snapshot remained live.
The local Python 3.9 smoke had passed that assertion; Python 3.12 exposed the
retention. Inspection found the recursive local DFS function held a reference
to itself through a closure cell and also captured the snapshot. Successful
discovery could retain a snapshot too; cancellation made the retained owner
visible in the tested schedule.

[inferred] This is a host-prototype defect and a warning about the experiment's
original reliance on incidental cyclic collection, not a demonstrated Laser
defect. The correction uses an iterative DFS and disables cyclic collection
during the retention-sensitive experiment so collection timing cannot hide
the cycle. The oracle and lifetime assertion remain unchanged. The
[retained source patch](raw/hetzner-1/revision-retention-fix.patch) reconstructs
the change; reverse it against the current model to reproduce the old code.
Avoiding this cycle does not test whether Laser programmers can reliably break
necessary managed cycles on every exit path; that remains an M1 comparison case.

[observed] [The corrected run](raw/hetzner-2/revisions.json) passes all 44
candidate cases with cyclic collection disabled, zero oracle mismatches, and
zero invariant failures. Body-only editing reused all 1,000 root answers;
interface editing recomputed six and reused 994. Missing-input creation,
generator identity, cancellation, and both stale-worker schedules passed,
including restoring the original values through undo before old work completes.
After release, one snapshot with 1,001 summaries remained. These are logical
structure counts, not measured heap bytes or proof of constant-time reuse.

[observed] The four controls produced 218, two, one, and one answer mismatches
respectively for omitted negative dependencies, accepted stale completion,
published cancelled prefixes, and omitted generator identity. The complete
expected answers and recomputation/checkpoint counts match run 1; only retention
changed. The corrected candidate process took approximately 0.60 seconds and
the five-variant runner 3.12 seconds on this host. These are single descriptive
observations, not benchmark estimates. See [the lane's limits](revisions/README.md).

[observed] A code reviewer questioned the 218 total. An
[unchanged-source third run](raw/hetzner-3/revisions.json), with
[metadata](raw/hetzner-3/metadata.json), reproduced all five variants' semantic
totals exactly. The reviewer had counted only the initially missing `future`,
overlooking deletion/recreation of `m0004`: its five downstream roots also
acquire omitted negative dependencies. Two comparisons have one mismatch and
36 have six, totaling **218**. The [mechanical audit](raw/revision-review-audit.json)
and [review disposition](../../llp/reviews/0001.015-workload-contracts.code-disposition.md)
preserve the check. No measured number or executable source changed.

## Durability: explicit uncertainty and publication authority

[observed] [Raw durability evidence](raw/hetzner-1/durability.json) records 41
launched and reaped children. All candidate checks passed: nine process-kill
boundaries, 18 boundary error/cancellation cases, eight synthetic fsync error
returns before/after effect, real writes limited to three bytes per call,
ordinary acknowledgement, stable-ID retry including after later publications,
and same-ID/different-input refusal. Five malformed/corrupt recovery fixtures
were refused. About 18 KB of fixture data remained before temporary cleanup.

[observed] With publication authority spanning the expected-revision check
through root synchronization, one competing writer succeeded and the other
conflicted. The deliberately unlocked version let both report `Durable`, while
the recovered root contained only the second writer's operation. The oracle
detected this lost acknowledged update.

[observed] Under the separately named finite persistence model, the candidate
had zero failures across 15 crash images. Removing the object flush produced
six failing images out of 39; acknowledging before root-directory sync produced
one of 15; reporting non-publication after an uncertain replacement produced
two of 15. These are finite model results under successful-sync and atomic
old/new-root assumptions. They do not qualify ext4 or hardware for power loss.

[inferred] Carry forward conditional publication and distinct known
non-publication/durable/unknown outcomes, with stable operation identity and
explicit deduplication retention. A client receiving no reply does not know
which internal barrier was reached. Process death preserves OS caches; synthetic
fsync errors are wrapper injections, not real device failures. See the
[protocol, model, and limits](durability/README.md).

## Reproduction and interpretation

Run on a Linux/POSIX host with Python 3.12+, clang++, libcurl development files,
and sanitizer support already installed:

```sh
python3 experiments/0001.015-workload-contracts/run.py --output /absolute/new/evidence-directory
```

The directory must not exist. To investigate a changed lane, add
`--lanes revisions` (or another lane); previous evidence remains intact.
Each lane also documents an independent invocation. There are no downloads,
fixed ports, production services, real power cuts, or changes to the repository
gate. Loopback HTTP and temporary filesystem writes are explicit adapter tests.

[inferred] These probes test correctness contracts and detect deliberately
broken variants. They do not measure Laser-generated code, static rejection,
native representation, agent repair effort, a matched incumbent performance
advantage, complete application ergonomics, or the specialized GPU, crypto,
real-time, Unicode, and distributed protocols in the other surveys. The next
language experiment must implement equivalent Laser interfaces and negative
programs, then measure the costs. For M0 application cases, express observations
through the existing event format and named relations; these incumbent oracles
are reference checks, not an additional mandatory M0 harness. The full index
and storage cases stay with their corresponding toolchain/storage work.

## Review

[observed] [Sol](../../llp/reviews/0001.015-workload-contracts.code-sol.md) and
[Grok](../../llp/reviews/0001.015-workload-contracts.code-grok.md) reviewed the
same frozen code/evidence packet independently. Sol found no material issue;
Grok's sole aggregate-count finding was checked and resolved by the unchanged
rerun described above. Two directional panel passes are recorded in
[the RFC](../../llp/0001.015-cross-workload-contracts.rfc.md#8-review-and-disposition).
The panel did not converge on adoption guidance. The RFC remains Draft and
records the remaining enforcement, composition, and product-mapping questions.
