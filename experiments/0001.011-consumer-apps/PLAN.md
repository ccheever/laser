# Consumer application experiments

Date: 2026-10-21. Owner: Codex, requested by ccheever.
Research: [LLP 0001.011](../../llp/0001.011-consumer-apps-and-interview.research.md).

[confirmed] ccheever, 2026-10-21: requested running the proposed experiments
and authorized the Hetzners. This plan precedes implementation and measurement.
It covers three bounded application experiments, not a Laser compiler, an
Interview migration, a new repository gate, or a production library.

## Context and scope

[observed] Laser has no compiler. Foundation is empty; the root and current
language, toolchain, and interop documents remain Draft. The relevant context
is [records](../../llp/0001.002-fire-language.spec.md#42-composite-types),
[resources](../../llp/0001.002-fire-language.spec.md#88-resources),
[queries](../../llp/0001.003-fire-toolchain.spec.md#23-queries), and
[product protocol preservation](../../llp/0001.004-fire-targets-interop-and-migration.spec.md#74-product-protocol-preservation).
The existing 0001.015 and 0001.016 experiments already cover abstract lifetime,
durability, and copied-inspection contracts. This work tests application seams.

[inferred] These probes can demonstrate host-language behavior and the cost of
particular implementations. They cannot measure Laser performance, its checker,
human productivity, agent productivity, UI quality, or full-product readiness.
No new language direction is ratified. Extend the existing research and report
the evidence, including failures; hand-off is `llp-maintain` for reconciliation.

## A. An editable nullable field across boundaries

[inferred] Add an optional profile field to two small strict-TypeScript slices:
ordinary handwritten boundary types/validation and an inspectable shared field
descriptor with explicit public/editable projections. Both must execute form
state, JSON request decoding, authoritative validation, SQLite persistence,
and public response decoding. Preserve an old client/storage version and test
upgrade, old-reader compatibility, omitted/set/clear, unknown and forbidden
fields, invalid raw input, and rejected updates. Distinguish editing form text
from a validated command. New private fields must not become public by default.

[inferred] Require equivalent successful values and error categories against
an independent table of cases, plus strict type-checking. Broken controls must
expose omission/null conflation, private-field leakage, and invalid-input
acceptance. Count declarations and edit sites descriptively, including the
descriptor machinery; do not claim time or productivity improvements. This
is a runnable small vertical slice, not Interview's real UI or a Laser type
system comparison. Nominal versus structural Laser records remains untested.

## B. Drafts, uncertain publication, and account changes

[inferred] Exercise an unchanged, hash-pinned copy of Interview's `drafts.ts`
through a real SQLite adapter. Test reopen, overlapping writes with controlled
completion order, account/backend partitioning, publication markers, and stale
marker versus a later edit. Use explicit barriers, not timing sleeps.

[inferred] Add a separate experimental durable publication coordinator and
SQLite server adapter. Test queued offline work, process interruption at named
commit boundaries, lost acknowledgement and retry, idempotency-key/payload
binding, permission revocation, draft retention on refusal, account switch and
late completion, and an old failure after a newer edit. Require no duplicate
publication, unauthorized new publication, cross-account callback, lost
acknowledged draft, or deletion of newer text. A valid queued operation must
eventually publish when authority and connectivity return. Deliberately broken
controls must fail the corresponding observable oracle. Record actual process
IDs and distinguish process death from physical power loss. This coordinator
is new experiment code, not a claim about Interview or Snapback's behavior.

## C. Local optimization of an application kernel

[inferred] Extract a bounded numeric ranking/join workload from the patterns
in Interview's `project.ts`: suppress sample answers when a real provider
answer exists, rank, and attach ordered comments and votes. Compare a direct
TypeScript implementation, indexed TypeScript, and indexed dependency-free
Rust using identical inputs, semantics, output oracle, and work bounds. Include
small/ordinary/stress fixtures, empty input, ties, missing related rows, and
sparse IDs. Check complete outputs, not just a self-reported checksum. A
deliberately wrong tie/order or visibility control must fail.

[inferred] Report cold invocation/serialization separately from warm kernel
timings; both indexed arms must include index construction and output creation.
Use at least 30 measured kernel iterations after warmup, alternate execution
order across repeated batches, pin compiler versions/flags, and retain raw
samples and source hashes. Report median and tail observations without claiming
statistical significance or a Laser speedup. Include a competent optimized TS
control so algorithmic improvements are not attributed to native code. The
kernel omits text/UI/network work and does not establish whole-app performance.

## Execution and review

[observed] Initial preflight qualified `expo-build-1000` / `expose-builder-pixel`:
96 logical CPUs, approximately 230 GiB available RAM, 46 GiB free disk, and
one-minute load 15.32. Other jobs are running. Node is 24.13.1; Rust must be
resolved from the existing toolchain rather than installed. The warm workspace
is `/home/ccheever/projects/fire-experiments/lanes`.

[inferred] All three lanes author only their assigned local subdirectory under
this experiment. The parent transfers them to a new bounded directory under
that warm root and runs measured work sequentially, at most two compiler jobs.
No clones, installations, production services, or unrelated file changes.
Recheck host load before timing. Record commands, tool versions, source hashes,
child PIDs, exits, and raw results. Never overwrite an earlier run; signal only
recorded task PIDs. Local correctness checks are allowed and labeled separately.

[inferred] Use the `orchestrate` and `style` skills. Freeze one local source and
result packet for mutually blind reviews from Codex gpt-6.1-sol xhigh and Grok
4.7. Reviewers are read-only: one reviewer, no spawning, clones, or remote
commands. Preserve only reviews actually received. Resolve material findings,
rerun affected cases, then run the repository's existing `npm run check` after
staging new files. No changes to its gates or thresholds are part of this work.

## Review follow-up protocol, fixed before the second kernel run

[observed] Independent review found that reversing a three-arm order leaves
the middle arm fixed. The first run is retained as exploratory evidence; it
does not isolate execution-position effects. [inferred] A separate follow-up
rotates the three arms so every arm occupies every position once per fixture.
Keep fixtures, kernels, compiler, correctness oracle, sample/warmup counts,
and acceptance unchanged. Report the runs separately and retain all outcomes.
This corrects the instrument; it neither changes a target nor selects a faster
implementation after observing results. The original process-boundary and
short-warmup limitations still apply.
