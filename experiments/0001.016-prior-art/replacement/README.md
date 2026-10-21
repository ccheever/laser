# Interfaces and replacement probe

[inferred] This standalone extension tests the host/cache questions in
[LLP 0001.016 §4.6](../../../llp/0001.016-prior-art-integration.rfc.md#46-generated-interfaces-loading-replacement-and-replay)
and [probe C](../../../llp/0001.016-prior-art-integration.rfc.md#7-consolidated-experiments-and-acceptance).
It is Python arithmetic compilation plus a Node process host, not Laser,
wasmi, QuickJS, browser, native fault recovery, or an implementation language choice.

From this directory with system Python 3.9+ and Node 20+ (no packages):

```sh
python3 run.py --output /absolute/new/result.json
```

The output path must be absolute and nonexistent. Its sibling
`result.fixtures.json` must also be new. Both are created exclusively; the
runner never overwrites previous evidence. The fixture is serialized before
measurement. Runs are bounded by a 30-second deadline per Node process;
`--child-timeout-seconds` permits a positive deadline up to 60 seconds.
No sleeps, fixed ports, network, installs, clones, or shared temporary paths occur.

[observed] `fixtures.py` defines 30 predetermined sequences, each with seven
revisions, over eight small modules: 210 revisions and 1,680 module checks per
arm. Each sequence starts a fresh cache session. The edits are body, interface
rejection, interface restoration plus layout reordering, dispatch, test input
and expected values, and retained-state descriptor. Cases alternate input-type
and effect mismatches. A retained array in the previous field order is refused;
the final explicit compatible descriptor is accepted. Source-derived interface
metadata is a JSON fixture here, not a generated Laser interface or ABI verifier.

[inferred] Cache validity is split into interface, executable, test evidence,
and state admission. Python compiles arithmetic to actual code objects with
field offsets. Direct held-out execution runs each revision independently of
cached test evidence. The fresh Node oracle uses a separately written tokenizer
and recursive-descent evaluator over named fields, fully checks every revision,
and uses neither Python artifacts nor cache stamps. A hand-calculated baseline
anchor checks `[130, 134, 152]`. Both implementations consume the same public
source fixtures; agreement tests this tiny language, not arbitrary programs.
Six missing-key controls independently omit interface, body, layout, dispatch,
test, or retained-state identity. Each must produce an answer/value mismatch,
not merely crash. Raw records retain compact witnesses and every candidate
revision's recomputation, artifact bytes, generation origins and timings.

[observed] The earlier
[0001.007 runtime experiment](../../0001.007-portable-runtime/REPORT.md#correctness-and-replacement-boundaries)
used a synchronous generation-token callback model, fallible preparation with
pure startup, and 256 copied designated bytes. It did not run OS callbacks,
retained host pointers, migration, or isolation after a candidate mutation.
The earlier [0001.015 revision probe](../../0001.015-workload-contracts/revisions/README.md)
tested summary-query dependencies, not exact executable/test/state identity.
These sources remain untouched. The standalone extension avoids rebuilding or
changing their locked engine implementations and replaces those specific
assumptions with Node child domains and real host pipe ingress.

[inferred] The runtime host starts an old module in a child process, executes
it, and registers a callback from a separate producer's stdout OS pipe. The
producer acknowledges readiness and blocks on an IPC release message. Replacement
therefore occurs while a real callback remains pending, with no timing guess.
The producer then emits two identical JSON callback records. Generation checks
and deduplication precede module entry; pinned completion metadata and the old
module process survive until host completion drains. A live-current callback
and rejected/isolated-failure replacements exercise successful delivery, so the
probe cannot pass by refusing everything.

[inferred] Candidate construction and migration execute actual JS and can throw
after mutating state. Isolated candidates receive serialized designated state
in a separate OS process. Their failure closes only that candidate process;
the old process remains callable. Shared construction/migration mutates the
old process's state. The candidate policy marks that domain damaged and starts
a fresh reset generation; the broken controls instead enter the mutated old
domain. Additional broken controls exercise stale entry, premature retirement,
duplicate delivery, and incompatible import activation. Compatibility metadata
and generation publication are trusted host policy fixtures, not authentication.
No irreversible external candidate effect, hostile native code, arbitrary heap,
active frame migration, concurrent module calls, or cross-process shared memory
is modeled. Catching a Node exception does not demonstrate native trap isolation.

[inferred] Python's independent runtime oracle checks fixed literal state and
payload outcomes, process separation, event order, active generation, refusal,
duplicate/stale delivery, entry after damage/retirement, and complete drain.
Each of 10 candidate cases and six broken cases runs three times. Every case
must progress under reliable local IPC, scheduled child processes, bounded JSON
messages and one serialized module call at a time. The producer must exit,
both callback records must arrive, and all domain processes must be reaped.
Timeouts/missing output never count as a control counterexample. The runner
records owned PIDs, commands, exits, signals, source/code hashes, and per-domain
memory/CPU observations. On termination the Node host signals only its recorded
children and reaps them. A timeout is a failed/incomplete measurement.

[inferred] Isolated construction and migration traps must report the exact
post-mutation `count = 999`; migration must also report `total = 6`, copied
before the trap. Nine deterministic oracle checks remove each required field
from copies of the safe recorded traces, one field and repetition at a time.
Each copy must fail only the targeted candidate's mutation predicate, while
the actual traces remain accepted. Original observations remain unchanged.

[inferred] The integrated termination check holds the shared-trap RPC reply
after mutation, at the restart boundary, then signals only its launched runtime
PID with SIGTERM. It invokes the normal runtime's recorded `process.execPath`
directly so a version-manager launcher cannot intercept that signal. Shutdown
synchronously fences new spawns, aborts waits and RPC
continuations, and awaits every registered child. The independent Python check
requires the pending trial to abort, no generation-2 restart, matching spawn/exit
PID ledgers and zero children after drain. Its expected handled exit status is
143; termination evidence is separate from the normal runtime case verdicts.

[inferred] Timing distributions are descriptive: 210 warm/cold revision samples
and three samples per runtime case, on a shared unpinned host. Cold Python means
an empty cache in the same process, not cold disk. Warm timing includes key
hashing, checking, direct execution and cached-test lookup; baseline revisions
also start empty. The Node fresh interpreter is an independent correctness
oracle; its speed is not an equivalent compiler comparison. Runtime pause
includes snapshot RPC, process startup/construction/migration, validation and
publication, but excludes the deliberately held callback drain. Parent CPU
excludes child CPU; raw close records separately report child lifetime CPU.
Artifact bytes are exact serialized payload/code-object bytes and ASCII key
bytes, not total Python allocator memory. Node RSS/heap records include runtime
and allocator overhead; process exit is the reclaim boundary, not a measured
GC algorithm. Post-drain cache object weak references and empty owned-process
sets check reclamation. No Laser performance target is claimed or selected.

[inferred] Parent integration owns remote transfer/serial measurement, repository
staging and `npm run check`, RFC interpretation, and independent review. The
runner emits all independent verdicts and exits nonzero if a candidate fails,
a missing-key/broken control is not detected, or post-drain ownership remains.
