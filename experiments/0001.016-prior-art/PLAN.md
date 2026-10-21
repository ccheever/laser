# Prior-art integration experiments

Date: 2026-10-20 Pacific. Owner: Codex, requested by ccheever.
Proposal: [LLP 0001.016](../../llp/0001.016-prior-art-integration.rfc.md#7-consolidated-experiments-and-acceptance).

[confirmed] ccheever, 2026-10-20: requested running the experiments and authorized
using the fleet. This plan precedes implementation and measurement. It allocates
bounded experiment harnesses, agent trials, and results, not a Laser compiler,
production library, consumer port, or new repository gate. Earlier twenty child
probes are represented by the RFC's four consolidated probes; optional graph
collectors and RPC pipelines remain separate future experiments.

## Governing context and evidence limits

[observed] Foundation is empty. The current root and design remain Draft.
The relevant context is [the RFC's baseline](../../llp/0001.016-prior-art-integration.rfc.md#2-what-the-current-design-already-supplies),
[resources](../../llp/0001.002-fire-language.spec.md#88-resources),
[queries/Pilot](../../llp/0001.003-fire-toolchain.spec.md#23-queries),
[target traps](../../llp/0001.004-fire-targets-interop-and-migration.spec.md#11-trap-boundaries),
and [declared-state reload](../../llp/0001.007-portable-execution-and-reload.rfc.md#5-reload-at-an-explicit-state-boundary).
The ten research reports supply mechanisms and falsifiers, not evidence that
Laser implements them. Reuse the existing 0001.007 and 0001.015 experiments where
they supply a relevant host boundary; preserve their historical evidence.

[inferred] These prototypes can test host contracts, finite models, cache
dependencies, and an incumbent-language agent-interface comparison. They cannot
establish Laser static rejection, generated-code performance, compiler latency,
browser/Wasm conformance, full-product ergonomics, or arbitrary distributed
correctness. A Python or Node implementation is a surrogate, not a choice of
Laser's implementation language. Any narrower substitution is reported explicitly.

## Frozen questions and acceptance

### A. Agent repair and incomplete edits

[inferred] Run twelve codec/callback/resource repair tasks in two fresh-session
arms using the same fixed subject model (`gpt-6-astra`, high), task, source, public tests,
and underlying inspection handlers. The control gets source access, ordinary
debug/inspection output, and prepared context. The candidate gets structured
semantic context and copied inspection responses. Neither arm sees private
grading cases, reference repairs, the other arm, or results before completing.
Use six control-first and six candidate-first pairs. Execute at most two model
trials concurrently, with a fixed per-trial timeout and no result-driven retries.
Keep failed and timed-out trials. Each trial has a 180-second limit. Freeze
fixtures, grading, prompt templates, and limits before the first model trial.

[observed] A pre-trial CLI attempt could not start `gpt-6.1-sol` because that
model is unsupported by the local ChatGPT-account runtime. The collaboration
runtime supports it for implementation and independent review. A separate
`gpt-6-astra` CLI preflight returned successfully; it is the pinned subject model
for both benchmark arms. This decision preceded all fixture trials, so no
repair results influenced model selection. Startup evidence is retained in
`raw/preflight/local-subject.json`.

[inferred] Grade repaired source against independent held-out behavior, ignoring
changes to public tests or local tooling. Record successful repairs, false
success claims, timeouts, input/output tokens, full tool transcripts, total wall
time including preparation, and per-arm context bytes. The RFC's candidate
criterion is unchanged: equal correctness/no stale successful mutation and at
least 20% lower median total context or repair time against the competent
control. A small synthetic sample is exploratory; hosted model latency and
single-run variation limit causal claims. If only the request/context portion
can be implemented, label it as that portion, not a Laser semantic-service result.

[inferred] Separately run thirty predeclared edit sequences against fresh
recomputation, including incomplete edits, unknown versus omitted fields,
stale revision rejection, reset/reload identity invalidation, and copied
inspection that does not retain live targets. Deliberately stale/retaining
controls must be detected. This is not a replacement for the agent trials.

### B. Service lifecycle and failure

[inferred] Compare ordinary guards/enum state with owned state transitions,
and task-only continuation with an isolated worker/broker. Use real asynchronous
host work and deterministic barriers, not sleep-based guesses. Reuse the
0001.015 lifetime fixtures or their explicit observations, and extend them with
post-mutation failure while host work remains pending.

[inferred] Exercise wrong order, duplicate and late completion, close refusal,
revocation, disconnect after a committed write, and trap after mutation. Check
actual payloads and externally visible events with an independent oracle.
Require no unauthorized delivery, blind duplicate retry, premature reuse, or
continuation through damaged state. Valid schedules must complete under the
named progress assumptions. Record retained ownership, restart, copies, PIDs,
and post-drain resources. At least one deliberately unsafe control must fail
each central oracle. This tests only the chosen host, not every Laser target.

### C. Interfaces and replacement

[inferred] Run thirty predetermined body/interface/layout/dispatch edits against
independent fresh checking/execution. Interface, executable, test, and retained
state dependencies must be distinguished. Include deliberate incomplete-key
controls. Measure correctness first, then descriptive cold/warm timings,
recomputed entries, code/cache size, and retained generations.

[inferred] Extend the existing runtime experiment's replacement question with
an actual pending host callback. Compare reset with declared-state replacement;
trap during candidate construction and migration. Old state may survive a
candidate trap only in the isolated arm; shared-domain continuation is a broken
control. Verify no stale entry, incompatible activation, duplicate delivery,
or premature old-code retirement, with progress as well as refusal. Retain the
original experiment unchanged. A standalone extension must identify which
runtime/host it actually exercises and what it does not reproduce.

### D. Reactive and replicated laws

[inferred] Use finite exhaustive models where the state space fits, recording
the precise domain and explored-state/transition counts. Compare a two-registration,
two-generation reaction library to an independently written ordinary state
machine. Cover presence versus false, initialization/reset, ordering, close,
late completion, and callback fencing. Test a correct nontrivial completion
trace as well as invalid schedules; do not pass by refusing everything.

[inferred] For three replicas, compare an accumulating-set threshold protocol
to a direct set oracle with duplicate deliveries, seals before data, membership
epochs, and unknown versus definitive answers. Separately test concurrent
removal of the last two administrators against an explicit coordinated control.
Require no false definite answer or invariant violation in accepted candidates.
Broken controls must expose premature completeness, stale-epoch use, and the
difference between convergence and invariant preservation. State assumptions,
remaining liveness obligations, and evidence scope; finite exploration does
not prove an unbounded protocol or Laser lowering.

## Execution, ownership, and review

[observed] Initial preflight of `expo-build-1000` (`expose-builder-pixel`) found
96 logical CPUs, about 253 GB available RAM, 36 GB free disk, and load 49.8.
Other jobs are active. The warm root is
`/home/ccheever/projects/fire-experiments/lanes`; no clone is needed. Local control
runs on `Charlies-MacBook-Air.local`, with 34 GB RAM and 186 GB free disk.

[inferred] Assign B, C, and D to separate subdirectories under the new
`0001.016-prior-art-20261021T0535Z` lane on that host. Authoring agents edit only
their assigned local experiment directories; the parent transfers and runs
them serially on the qualified host, compiling at most two jobs concurrently.
A's hosted model calls use the local control machine, at most two at a time;
its deterministic checks also run on the fleet. Recheck load before measured
work. No installations, clones, production services, fixed ports, device
operations, or unrelated directory changes are authorized by this experiment.

[inferred] Record source hashes, commands, versions, load, launched child PIDs,
exit status, raw observations, and interpretation. Run output goes to a new
directory; never overwrite earlier evidence. Only signal recorded task PIDs.
Keep every wait attached to the tool harness. Preserve initial failures and
patches; do not weaken an oracle to make a candidate pass. No wall-time sleeps
determine correctness. Every runner reports all independent case failures.

[inferred] Freeze completed source and evidence for mutually blind reviews by
Grok 4.7 and Codex gpt-6.1-sol xhigh under the `orchestrate` workflow. Reviewers
receive read-only local packets, cannot spawn or run remote commands, and do
not count the authoring session as independent. Check findings, revise if
needed, rerun changed probes, and record exact reviewed versus final hashes.
Update the RFC and a result report without ratifying the language design.
