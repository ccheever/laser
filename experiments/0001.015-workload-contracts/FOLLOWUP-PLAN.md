# Capture-release and reentrant-publication follow-up

Date: 2026-10-20 Pacific. Owner: Codex, requested by ccheever.

[confirmed] ccheever requested both proposed follow-up experiments and Hetzner
execution. This authorizes their source, runners, evidence, and an update to
[LLP 0001.015](../../llp/0001.015-cross-workload-contracts.rfc.md). It does not
allocate a compiler implementation or ratify the language design. This plan is
written before either implementation or measured run. Earlier source, plans,
raw runs, and review packets remain unchanged.

## Questions and fixed acceptance conditions

### 1. Native capture release

Implement a realistic application → listener/closure → application cycle with
C++ reference counting and explicit edge breaking; no tracing collector may
make it pass. A pending host operation has independently owned backing and a
generation-fenced completion token. The native reference graph must be real,
not a table whose counters are manually cleared to simulate deallocation.

Exercise successful completion, cancellation with completion delayed, close
before completion, stale completion after slot reuse, close inside an active
callback, and repeated create/update/close/drain. Include failure/refusal paths
that can leave work pending. At close, no operation-owned strong path may retain
an application callback or its captures. With outside application owners dropped,
the graph must be destroyed before drain, except for captures actually in an
already-running invocation; those must die when that invocation returns. Backing
must stay live and readable until the host acknowledges retirement, then all
tracked operation allocations must return to baseline. A new application
invocation after close, stale generation delivery, or premature backing release
fails even if no crash occurs.

Measure actual destructor/allocation events and weak-observer liveness outside
the implementation, plus declared strong ownership edges at checkpoints. Keep
native allocation accounting separate from portable event observations per
[the trace contract](../../llp/0001.003-fire-toolchain.spec.md#32-the-trace).
Weak observers are test instruments, not a proposed Laser API. Report exactly
what tracked bytes include; do not call them whole-process memory.

Deliberately broken controls must expose: gated-but-retained application capture,
unbroken application/listener cycle, operation backing released at logical close,
and missing generation/closed-delivery fencing. The first two must fail even
when callback-delivery output is otherwise correct. Take measurements before
any test-only cleanup of deliberate leaks.

### 2. Synchronous foreign callback during revision publication

Extend the real libcurl pause/unpause boundary from the earlier experiment.
Capture an expected revision, call a host function that synchronously invokes a
value-returning callback, then attempt publication. The callback can edit state,
edit and undo to equal values, close the subscription, or close/reopen a slot
with a new generation. Include a no-change successful path and stale completion.
Require actual callback entry and return while the foreign call is on the stack;
do not replace a value-returning callback with a queued notification.

The candidate must preserve exact byte acceptance/return values, reject stale
or closed publication, keep the published value consistent with its recorded
revision, and terminate without deadlock. The final conditional installation
must have a documented serialization assumption; no claim about arbitrary
cross-thread or cross-process writers follows. An independent observer checks
the named ordered events and public post-state, not just the candidate's verdict.

Broken controls must include check-before-callback-only publication, value-only
ABA checking, and failure to fence closed/reused subscriptions. A queued-callback
control must be caught for violating the synchronous-return contract even if it
avoids a stale write. Watchdogs detect hangs; time is not a schedule input.

## Execution

Use existing warm directories under
`/home/ccheever/projects/fire-experiments/lanes/0001.015-followups-20261021T0651Z`.
Assign capture release to `expo-build-450a` (12 logical CPUs, load below 1,
about 121 GiB available memory and 46.8 GB free disk at preflight). Assign the
libcurl composition lane to `expo-build-1000`, where its development library is
already installed. Other low-load Hetzner hosts lack curl development files;
no package install is needed. Record fresh environment/load in each run.

Use one compiler job and one measured child at a time per box. No fresh clone,
service changes, internet request, fixed port, or changes to another lane.
The libcurl adapter uses loopback on an ephemeral socket with deterministic
pause/barrier ordering. This authorized host integration test is separate from
the ordinary hermetic repository gate. Record source hashes, commands, compiler
and library versions, launch PIDs, exits, and timeouts; reap every child. Compile
native probes with ASan/UBSan and fatal sanitizer recovery. Preserve any failed
measured run and source delta before correction; never relax an oracle for green.

## Interpretation and review

These are native surrogate protocol experiments. They cannot validate Laser's
checker, programmer repair effort, allocation budgets, all foreign hosts, or
the general adequacy of explicit cycle breaks. The composed callback result
tests its stated host/serialization assumptions only. Keep errors in the
candidate separate from errors in the measurement instrument.

Have Sol and Grok independently inspect the same bounded source/evidence packet.
Update the report and existing RFC with observed results and remaining limits;
preserve the previous panel disagreement. These follow-ups add evidence rather
than reopening the prior two-pass panel or accepting a language mechanism.
