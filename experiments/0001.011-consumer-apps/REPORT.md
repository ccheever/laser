# Consumer application experiment results

Date: 2026-10-21. Research: [LLP 0001.011](../../llp/0001.011-consumer-apps-and-interview.research.md).
Protocol: [plan](PLAN.md). These are TypeScript, Rust, and SQLite experiments;
Laser has no compiler. This report does not ratify a language design.

<a id="conclusions-for-fire"></a>

## Conclusions for Laser

[observed] The three probes establish bounded behavior in existing languages:
both contract implementations passed the 25-case corpus; the publication
prototype passed nine failure/recovery scenarios; and the balanced-order
stress run measured 1,116 ms direct TS, 28.2 ms indexed TS, and 6.55 ms indexed
Rust with equal complete outputs. Source, failed attempts, both performance
runs, independent reviews, and reproduction commands are retained below.

[inferred] The design implications are practical. Make projections, partial
updates, and collection operations convenient without losing domain identity
or hiding copies. Connect input/result/error/version contracts through
inspectable library tooling. Provide reusable durable-operation and lifetime
APIs so every screen does not reconstruct retry, revision, and ownership
rules. Preserve a local route to compact representations and native kernels.
These conclusions favor completing ordinary application programming support;
they do not select structural typing, an ORM, a UI toolkit, or new keywords.

[observed] Convenience remains the largest evidence gap: the descriptor had
fewer arm-specific maintenance locations but more implementation lines, and
neither arm was tested in a timed feature-edit trial. [inferred] Evaluate
successful checked changes and elapsed time before token savings, following
[Laser's goals](../../llp/0000.000-fire-goals.principles.md#1-extremely-agent-native).
The [prioritized follow-ups](../../llp/0001.011-consumer-apps-and-interview.research.md#71-highest-value-follow-ups-after-the-experiments)
separate work possible now from claims that require executable Laser.

## What these experiments can decide

[inferred] The useful questions are whether a shared descriptor can preserve
everyday boundary semantics, whether explicit durable operations prevent
ordinary application failures, and whether one local data-processing change
can improve performance without changing the caller's result. They are smaller
than a complete Interview port. UI, browser/native adapters, realtime streaming,
agent productivity, allocation accounting, and Laser's checker remain untested.

## A. Field evolution through form, JSON, SQLite, and old clients

[observed] The same 25 literal fixtures were run against two strict-TypeScript
implementations: handwritten command/public types and validation, and a shared
descriptor deriving those types and boundary operations. Both use explicit
public/editable projections, untrusted JSON decoding, real in-memory SQLite,
raw editable form state, and an old-reader adapter. All **50 baseline cases
passed** locally and on Linux. Omission/null conflation, private-field leakage,
and invalid-input acceptance were each detected on both arms: **six control
checks**, with 150 additional fixture executions preserved.

[observed] TypeScript 7.0.2 passed one strict positive compilation and
six intentional-negative compilations on both hosts. The negatives exercise wrong field
types, private-field exposure through the typed command, and unvalidated input
assigned to a validated command. This is runtime execution plus actual compiler
rejection, not type assertions standing in for tests. The first Linux attempt
could not launch the compiler because the copied package lacked its optional
Linux executable; the runtime checks still completed. That failed attempt is
retained in [the first run](raw/hetzner-data-lifecycle-1/metadata.json).
Reusing the host's existing TypeScript 7.0.2 installation, with unchanged source
and oracle, produced a fully passing [second data run](raw/hetzner-data-2/data/report.json).

[observed] The descriptor reduces the arm-specific locations to revisit for
this field from **seven to two**, but both arms retain **six shared locations**
in forms/storage. These are a static inventory, not measured edits. The
descriptor implementation is 69 lines versus 55 for the manual arm, and adds
five generic machinery regions and two type assertions. The full executable/
type fixture is 332 lines, including the runner and controls. SQL migration
and persistence remain handwritten. [The detailed inventory](data/NOTES.md)
accounts for these costs rather than treating generation as free.

[inferred] This supports an inspectable shared-contract library experiment.
It does **not** yet demonstrate that such a library makes people or agents
faster, or that Laser should adopt TypeScript's type-level machinery. The next
language-level test still needs nominal identity, convenient projections, and
partial updates in executable Laser. The compatibility policy also matters:
this old reader explicitly ignores unknown public fields, while command input
rejects unknown fields. An additive field is safe here because those policies
were designed and tested, not because every additive change is safe.

## B. Actual draft code and an experimental publication coordinator

[observed] The unchanged Interview `drafts.ts` at source SHA-256
`a48586af96803b4784bb34b0e139970b1c24481d1b0ad06dad54dbcea4d24d66`
passed the real-SQLite adapter checks on macOS and Linux. A newer save committed
before an older save; the stored and reopened body remained `new`. Three
backend/account partitions stayed separate. The current saved revision could
be marked published, while a late marker for an older revision did not mark
the newer edit published. The fresh-process read avoids relying on the source
module's in-memory draft cache. These bytes match `src/drafts.ts` at Interview commit
`845327fadcd7959425c578a84fd1c3d4df69103b`; a direct Git blob read
[verified byte equality](raw/preflight/interview-git-blob.json).

[observed] A **separate experimental coordinator** passed nine scenarios:
interruption after draft commit, enqueue commit, server commit before reply,
and client acknowledgement commit; permission revocation; account switch with
late completion; old refusal after a newer edit; offline queue progress; and
immutable operation binding. All **seven broken controls** produced observable
state errors. The Linux run recorded **58 exited children**, including six
deliberate SIGKILL interruptions at IPC barriers and no watchdog timeout.
See [the full result](raw/hetzner-data-lifecycle-1/lifecycle/result.json).

| Deliberate fault | Observed witness |
| --- | --- |
| Lose durable enqueue | Queued operation count 0 instead of 1 |
| Retry without deduplication | Two posts instead of one after a lost reply |
| Ignore current permission | A new post despite revocation |
| Deliver stale account completion | Callback and feedback delivered after switching to Bob |
| Delete a later edit | Newer draft removed by an older refusal |
| Never resume queued work | Operation remains queued after connectivity and permission return |
| Skip operation-binding refusals | Three conflicting calls returned existing success instead of refusing; stored payload/actor remained unchanged |

[observed] The coordinator uses separate SQLite client/server files and real
child processes, but calls its server adapter in-process. Actor identity is a
trusted authenticated input; authentication itself is not implemented here.
Transactions serialize ID binding, current permission checks, and publication.
The experiment does not test arbitrary network schedules or physical power
loss. Its callback count is a durable observable record, not execution of an
actual UI callback. No production Interview or Snapback bug is inferred.

[inferred] This strengthens the case for ordinary reusable library states:
saved revision, queued immutable operation, outcome unknown, acknowledged,
refused, and currently active screen/account generation. Cancellation alone
cannot replace them. It does not establish a need for new syntax. The current
Laser resource proposal already distinguishes logical close, operation outcome,
and retirement; application libraries need to carry that distinction through
storage and user-visible state with little repeated glue.

## C. Ranking and related-row joins

[observed] This probe takes the sample-suppression, ranking, vote, and ordered
comment-join patterns from Interview's `project.ts`. It uses numeric surrogate
rows with sparse safe-integer IDs, not the whole projection. Markdown, names,
dates, Unicode, network, UI work, and real database queries are excluded.
The [source pin](pipeline/source-pin.json) identifies the original patterns.
The direct TS, indexed TS, and indexed Rust arms return the same nested logical
result. A separate Python scanning oracle checks complete serialized outputs;
a hand-authored adversarial example checks the oracle itself.

[observed] The review follow-up rotated three batches so each arm occupied
each execution position once per fixture. All 48 complete outputs matched
again, both controls were rejected, and all 360 measured calls were retained.
The [second-run observations](raw/hetzner-pipeline-2/pipeline/samples.jsonl)
confirm the positions; the [summary](raw/hetzner-pipeline-2/pipeline/summary.json)
is separate from the original run. Kernels, fixtures, oracle, flags, and
sample/warmup counts were unchanged.

| Balanced-order follow-up | Direct TS median | Indexed TS median | Indexed Rust median |
| --- | ---: | ---: | ---: |
| 100 answers / 500 comments | 0.662 ms | 0.311 ms | 0.0502 ms |
| 10,000 answers / 50,000 comments | 1,116 ms | 28.2 ms | 6.55 ms |

[observed] The follow-up stress ratios were **39.6×** for indexing within TS
and **4.30×** for this Rust implementation over indexed TS. Median batch-average
whole-loop cost per call was 1,690 / 31.4 / 7.05 ms respectively; direct-TS
observed p95 remained 4.25 seconds. One-minute host load moved from 13.59 to
12.31. Balancing position removes that specific confound; the short warmup,
shared host, deferred collection, and small sample still prevent steady-state
or broad causal claims. The two runs are not pooled or selected by speed.

[observed] In the first exploratory run, all **48 complete batch outputs** matched. Four fixtures, three
arms, and 30 measured kernel calls per arm/fixture yielded **360 timed calls**;
the final output from each batch was checked. Broken visibility and ordering
controls were both rejected. The [summary](raw/hetzner-pipeline-1/pipeline/summary.json),
[raw samples](raw/hetzner-pipeline-1/pipeline/samples.jsonl), and
[failure list](raw/hetzner-pipeline-1/pipeline/failures.json) retain the results.

| Workload | Direct TypeScript median | Indexed TypeScript median | Indexed Rust median |
| --- | ---: | ---: | ---: |
| 100 answers / 500 comments | 0.678 ms | 0.307 ms | 0.0507 ms |
| 10,000 answers / 50,000 comments | 1,104 ms | 29.2 ms | 6.50 ms |

[observed] These individual intervals include rebuilding indexes, ranking,
joining, and constructing nested results. They exclude input decoding, final
serialization, and prior-output replacement outside the call. A separate
complete-loop timer includes replacement/reclamation occurring within the loop
and timer bookkeeping. Its median **batch-average per call** was respectively
0.704 / 0.323 / 0.0528 ms for the ordinary case and
1,660 / 31.3 / 7.05 ms for stress. This is a different statistic from the median
individual call; neither silently substitutes for the other. Deferred JS
collection remains uncontrolled, so equal memory costs are not established.

[observed] In that first run, indexed TS always occupied the middle execution
slot because the order was only reversed. This left position confounded with
arm; the reported native ratio is not a position-controlled causal effect.
On stress, indexing TS improved the median kernel observation by
about **37.9×**; indexed Rust improved on indexed TS by another **4.49×**.
Direct-TS stress tails were highly variable: observed p95 6.72 seconds and
maximum 7.77 seconds, versus a 1.10-second median. The shared host's one-minute
load was 21.82 before this run and 35.97 afterward. Each batch used only three
warmup calls. These ratios describe this run and implementation, not a stable
JIT state, a statistical confidence interval, or an application SLO.

[observed] Boundary work is separate and substantial in this text-protocol
fixture. The indexed TS stress subprocess spent 74.9 ms decoding and 22.0 ms
serializing; indexed Rust spent 5.45 and 3.51 ms. Cold subprocess totals were
230 ms and 23.2 ms respectively, including startup and transport. These are
one cold observation per arm, **not FFI/bridge measurements**. No actual
TS-to-native in-process adapter was built, so its cost remains unanswered.

[inferred] Two improvements need to be easy in Laser: changing the algorithm
locally while keeping ordinary application code convenient, and selecting
compact native representations for the remaining hot path. Native execution
does not remove the need for bounded work and suitable indexes. Conversely,
this result leaves room for a native benefit after the TS algorithm improves.
The optimization preserved this kernel's input/output contract; it did not
measure application call-site migration effort or prove that Laser can express
the same change. Collection APIs, data-layout control, cost explanations, and
cheap bulk boundaries remain concrete design priorities.

[inferred] The ordinary fixture's median is already below 1 ms in every arm.
Its results favor keeping easy code until a measured product budget calls for
optimization. The larger fixture is a deliberate scaling stress test beyond
the inspected bounded query sizes, not evidence that current Interview users
experience a one-second projection. Real app profiles must locate the hot path.

## Execution, reproducibility, and remaining limits

[observed] Fleet execution used the existing `expo-build-1000` alias,
`expose-builder-pixel`, with 96 logical CPUs. Other jobs were active. Initial
qualification, tools, source pins, exact commands, launch PIDs, and transfers
are retained under [raw/preflight](raw/preflight/metadata.json). Node was
24.13.1 on Linux and 24.21.0 locally; the fleet Rust compiler was 1.93.1.
No clone, package installation, production service, or repository gate was
added. The local `orchestrate`, `style`, and `llp-orient` workflows guided this
bounded experiment.

```sh
python3 experiments/0001.011-consumer-apps/run.py \
  --out /absolute/path/to/a-new-result-directory \
  --tsc /existing/typescript/lib/tsc.js \
  --rustc /existing/rustc
```

[observed] `--only data`, `--only lifecycle`, or `--only pipeline` selects a
single probe. Output directories must be new. The top-level runner captures
source hashes before/after execution, load, tool versions, child commands,
exits, and lane logs. Each lane retains its observations and deliberate failures.
Synthetic SQLite databases and the Rust executable remain on the fleet;
checked-in evidence contains JSON/text observations rather than binary builds.

[observed] Early failures are retained: the local lifecycle binding test's
setup initially contradicted its unchanged oracle; the setup was corrected.
A later local revision made draft revision allocation durable across deletion.
Pipeline preflight distinguished the tool shim's PID from the runtime PID.
Before fleet measurement, the pipeline runner was extended to accumulate
independent failures and measure whole-loop time as well as individual calls.
The incomplete Linux TypeScript package caused the first fleet compiler failure.
These are experiment development/qualification results, not failed Laser runs.

[observed] A post-measurement reference repair changed only the first-line
`@ref` comment in `data/contracts.ts`, producing a different file hash in the
review packet. The [retrieved measured bytes](../../llp/reviews/0001.011-consumer-apps-measured-source/contracts.ts.txt),
[complete diff](../../llp/reviews/0001.011-consumer-apps-measured-source/contracts.diff), and
[body-equality proof](../../llp/reviews/0001.011-consumer-apps-measured-source/proof.json) reconcile that difference.
The measured hash matches the run manifests; every byte after that comment is
identical. No executable content or declaration changed, and no result was
reblessed or rerun for this comment repair.

[observed] Independent Codex gpt-6.1-sol xhigh and Grok 4.7 reviews received the
same [frozen source/evidence packet](../../llp/reviews/0001.011-consumer-apps.input.md),
without one another's findings. Their actual reviews and scope limits are
preserved in [Codex](../../llp/reviews/0001.011-consumer-apps.code-sol.md) and
[Grok](../../llp/reviews/0001.011-consumer-apps.code-grok.md). Grok's first two
attempts returned no substantive final review; only its completed final text
is counted. Findings led to the provenance reconciliation, balanced-order
rerun, direct Git-blob verification, and narrower binding-control wording.
The [final bounded packet](../../llp/reviews/0001.011-consumer-apps.final-input.md)
contains those corrections and follow-up observations. This is code/evidence
review, not ratification of the research or Laser language design.

[observed] Both families completed the bounded final correction review and
reported no remaining material issue in that packet. Neither independently
reran the experiments. The final report integration remains the parent's
responsibility; measured source and raw results are retained for reproduction.

[inferred] The outstanding tests are material: actual Laser authoring and
checking; real web/iOS/Android integrations; sustained UI/account teardown and
retained memory; stream overload/resumption; real network/authentication
boundaries; concurrent devices; multi-provider jobs; complete feature edits
with people/agents; and steady-state performance with allocation and device
measurements. This report narrows what to build next without claiming those
questions are settled.
