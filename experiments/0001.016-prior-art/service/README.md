# Service lifecycle and failure probe

[inferred] This is experiment B from [the frozen plan](../PLAN.md#b-service-lifecycle-and-failure),
an incumbent-host surrogate for [LLP 0001.016 §4.3](../../../llp/0001.016-prior-art-integration.rfc.md#43-protocol-state-and-cancellation-outcomes)
and [§4.4](../../../llp/0001.016-prior-art-integration.rfc.md#44-failure-domains-must-isolate-the-state-they-abandon).
It executes Python and POSIX process/mmap/file operations. Laser has no runnable
compiler. The owned arm models consuming state transitions with runtime-checked
Python tokens; it establishes no Laser static rejection or ownership lowering.

Run with an existing Python 3.9+ on macOS or Linux, from this directory:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 run.py --output /absolute/new/output.json
```

The output must be a new absolute file path; existing evidence is rejected.
There are no dependencies, installations, network requests, fixed ports, or
build products. Each case uses its own temporary directory, which is removed
after raw bytes, audits, and events have been copied into the output. No sleep
selects a schedule. Ten-second pipe/process watchdogs report failure and kill
only an owned, recorded child PID. Every normal child is explicitly waited for,
and all parent pipe descriptors and mappings are closed. The runner reports
all independent case results and exits nonzero for a failed candidate, missed
control, unexpected child exit, timeout, or cleanup failure.

## Real host operation and declared contract

[observed] `host.py` is a child process that opens a file-backed read-only mmap
of a submitted binary payload. Its ready response proves that the mapping is
open before the scenario proceeds. The child waits on its command pipe while
retaining that mapping, a real pending host operation in a separate process.
An admitted `perform` reads the mapping into bytes, writes and fsyncs a sink,
and appends and fsyncs one non-idempotent effect in a shared local ledger.
It returns the actual payload through its result pipe. The operation keeps
its mapping until `retire`; mapping-close acknowledgment and process exit
are separate observations. The adapter retains its parent mapping until exit.

[inferred] These barriers are the explicit host contract under test. Close
immediately fences application delivery. The host refuses cancellation as busy;
that refusal retains the payload owner and forbids backing reuse. It does not
certify rollback or quiescence. With disconnect injection, the host commits
then closes its pipe without a result. The caller records unknown and uses
process exit to retire local storage; it never inspects the audit or sink to
decide the operation's API result. The oracle alone reads that separate evidence.
The unsafe retry really submits another operation and produces a second ledger
effect. This fixture tests the dangerous committed-disconnect schedule, not
arbitrary remote durability or distributed exactly-once behavior.

## Matched schedules and controls

Both the ordinary enum/guard baseline and the runtime owned-transition arm run
the same nine schedules:

| Schedule | Required observation |
| --- | --- |
| valid | exact binary payload delivered once and fully drained |
| wrong order | callback before host result refused; later valid result completes |
| duplicate | second completion notification refused |
| late close | pending work completes without delivery after logical close |
| close refusal | busy close preserves ownership and denies new submission, then drains |
| revocation | existing completion suppressed and new submission refused |
| stale generation | old notification cannot address a fresh pending slot; fresh work completes |
| premature reuse | closed backing retained until process retirement |
| disconnect | actual committed effect, unknown result, no blind retry, local retirement |

Eight matched unsafe controls bypass order, duplicate, close, refusal retention,
revocation, generation, reuse, or unknown-result retry protection. Early-release
controls actually close the parent's mmap and overwrite its backing while the
child's mapping remains open; the sink bytes therefore provide an independent
payload counterexample. No memory-unsafe native behavior is invoked.

[observed] The failure candidate starts a separate application worker while
a broker-owned host operation remains pending. The worker subtracts 10 from
one side of a 100-total invariant, records a diagnostic audit, then uses
`os._exit(73)` as a simulated Laser trap. It executes no application cleanup.
The broker invalidates that generation. Reads through an old handle and a
pending callback attempt go through concrete broker APIs and are refused.
The broker retires the host operation independently of abandoned application
code, starts a fresh worker from trusted initial values, and completes a fresh
operation whose callback actually executes in that worker. The old handle is
tested again after restart. The task-only unsafe control mutates the same
invariant, catches a simulated trap as a Python exception, then reads and
dispatches a callback through the damaged shared state. The independent oracle
must detect both access after the trap and the broken invariant.

## Evidence and limits

`oracle.py` imports no adapter implementation. It checks external event ordering,
exact source/sink/delivery bytes, effects in the independently read ledger,
initial/final host audits, delivery identity and multiplicity, close/revocation
fences, unknown outcomes and retries, damaged-generation access, fresh progress,
and process/descriptor/mapping cleanup. It uses fixed expected deliveries and
effect counts per schedule rather than an identical protocol state machine.
Unsafe controls pass the experiment only when their named violations occur;
unexpected host-evidence or cleanup failures cannot count as control detection.

Output includes every raw history and counterexample, sink bytes and digests,
host/domain audits, command vectors, runner/child PIDs, exit statuses, source
hashes and line counts, CPU/wall/check times, restart events, exact protocol
wire byte counts, known payload transfers, temporary file sizes, retained mmap
payload peaks and checkpoints, and post-drain resources. Payload/copy counts
are explicit logical bytes moved at named boundaries. They exclude Python
object overhead, allocator/RSS, kernel/page-cache copies, executable code, and
unobserved runtime allocations. Files remain until case teardown even after
mapping retirement; their size is reported separately. Repair time is explicitly
unmeasured: declared mutations are controls, not timed human/agent repair trials.
One run has 19 competent/candidate schedules, nine unsafe controls, and 35 child
processes. Timing includes local process startup and synchronous filesystem I/O;
it is descriptive, with no performance acceptance threshold.

[inferred] The trap is modeled, not a Laser trap implementation or native
memory-safety proof. Isolation here relies on separate OS processes, no writable
application-state aliases into the broker, generation-gated broker APIs, and
broker ownership of pending host leases. The payload mmap is intentionally
shared with the operation host and is governed by its separate retirement
contract. Unchecked native access, arbitrary raw aliases, cross-process shared
application state, browser/Wasm boundaries, multiple concurrent slots, fairness
under starvation, uncooperative hosts, OOM, crash-durability failures, host/device
quiescence, and production shutdown are not established. Finite deterministic
schedules earn tested evidence for this fixture; they do not prove all schedules
or any target's Laser recovery conformance. Passing both adapter arms establishes
no advantage for dedicated protocol syntax or ownership machinery.

The historical [0001.015 lifecycle probe](../../0001.015-workload-contracts/lifecycle/README.md)
supplies the distinct close/cancel/retirement observations reused here. Its curl
results are preserved; this experiment does not claim its declared mapped-file
host contract is libcurl's contract or rerun native curl conformance.
