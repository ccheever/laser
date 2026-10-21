# Native capture release and reentrant publication

Date: 2026-10-21 UTC. Status: measurements complete; Laser remains unimplemented.

[observed] Both corrected candidates pass: seven scenarios per lane, including
32 repeated lifetime rounds, and all nine designated broken controls detected.
The reentry lane required one instrument correction, described below.

[confirmed] ccheever requested both follow-up experiments on the Hetzner fleet.
The [plan](FOLLOWUP-PLAN.md) predates implementation and measurement. These
follow-ups address two missing observations identified in the earlier panel;
they do not rerun that panel or ratify its disputed adoption guidance.

## Method and evidence

[observed] Two implementation agents produced native C++17 probes and independent
Python observation oracles. The parent ran each on its assigned existing Hetzner
host, using warm experiment directories, one compilation and one native child
at a time per host. No packages, new clone, production service, or repository
gate were added. Native builds use clang 18.1.3 with ASan, UBSan, and fatal
sanitizer recovery; Python is 3.12.3. The reentry probe uses installed libcurl
8.5.0 and a loopback HTTP server on an ephemeral port. Each child has a recorded
command, PID, exit, timeout, and output. Unhealthy children cannot count as
successful negative-control detection.

| Lane | Assigned Hetzner | Evidence |
|---|---|---|
| Capture release | `expo-build-450a`, hostname `expose-builder-nothing`, 12 logical CPUs | [Metadata](raw/capture-release-450a-1/metadata.json), [observations](raw/capture-release-450a-1/observations.json) |
| Reentry/publication, initial run | `expo-build-1000`, hostname `expose-builder-pixel`, 96 logical CPUs | [Metadata](raw/reentrant-publication-1000-1/metadata.json), [observations](raw/reentrant-publication-1000-1/observations.json) |
| Reentry/publication, corrected oracle | Same assigned `expo-build-1000` host | [Metadata](raw/reentrant-publication-1000-2/metadata.json), [observations](raw/reentrant-publication-1000-2/observations.json) |
| Capture release, corrected supervisor | Same assigned `expo-build-450a` host | [Metadata](raw/capture-release-450a-2/metadata.json), [observations](raw/capture-release-450a-2/observations.json) |
| Reentry/publication, corrected supervisor | Same assigned `expo-build-1000` host | [Metadata](raw/reentrant-publication-1000-3/metadata.json), [observations](raw/reentrant-publication-1000-3/observations.json) |

[observed] The capture run started with a one-minute load of 0.20 and 46.8 GB
free disk; the initial reentry run had load 10.96 and 49.9 GB free. Other jobs
were present. Timings are descriptive and do not support performance claims.
Recorded source hashes were unchanged during each run. The original three-probe
[report](REPORT.md) and its raw results remain separate evidence.

## 1. Application capture release before host retirement

[observed] All seven candidate cases passed: success, cancellation with delayed
completion, close before completion, stale completion after slot reuse, close
inside an active callback, refused cancellation/cleanup, and repeated lifetime
cycles. The repeated case completes 32 create/update/close/drain rounds, with
three capture replacements per round. Across candidate cases, all 579 tracked
allocations have matched destruction/free evidence. No sanitizer diagnostic or
watchdog failure occurred.

[observed] This is an actual `std::shared_ptr` cycle:
application → listener → callable capture → application. The pending operation
separately owns its backing and completion token. Closing removes the operation's
listener and breaks listener → capture; external application ownership is then
dropped. Weak observers and actual allocation/destructor events agree on
reclamation. A borrowed stable registry address in the token is recorded
separately from strong ownership. Details and exclusions are in the
[lane README](capture_release/README.md).

| Checkpoint, close-before-completion candidate | Tracked application graph | Backing plus payload | Token plus operation |
|---|---:|---:|---:|
| Subscribed | 5,440 bytes | 2,160 bytes | 168 bytes |
| After close, external application owner dropped | 0 | 2,160 bytes | 168 bytes |
| Host retired, before fixture cleanup | 0 | 0 | 104 bytes |
| Drained, operation wrapper dropped | 0 | 0 | 0 |

[observed] These byte counts include instrumented object `sizeof` and separately
allocated payload arrays. They exclude shared-pointer control blocks, allocator
overhead, sanitizer storage, event buffers, and other untracked allocations;
they are not process memory usage. During close inside an active callback, the
stack-held capture keeps the 5,440-byte application graph live, with no
operation-owned strong path. It is reclaimed when the callback returns. Backing
remains readable until the scripted host retires it.

[observed] All four designated broken controls were detected before test-only
cleanup. Each has a healthy native exit and its expected semantic failure:

| Control | Observed violation |
|---|---|
| Gate delivery but retain capture | Public notifications remain correct, but the operation retains the 5,440-byte application graph after close |
| Leave application/listener cycle | Public notifications remain correct and the operation detaches, but the 5,440-byte cycle survives even after host retirement |
| Free backing at close | Lifetime checkpoint and subsequent host reads find backing absent before retirement |
| Omit generation fence | Old completion invokes the replacement registration; two notifications occur where only one is allowed |

[inferred] Callback suppression alone is an inadequate close contract. Detachment,
cycle breaking, and backing retirement have separate observations. This fixture
supports explicit edge breaks for this known graph, including active-call and
refusal paths. It does not establish a general cycle policy, a convenient Laser
API, concurrent safety, or a compiler's ability to enforce the contract.
Cancellation and retirement here are scripted host outcomes, not libcurl calls.

## 2. Real synchronous reentry during publication

[observed] The initial libcurl run passed six candidate schedules and detected
all five designated controls. The refusal candidate failed only the oracle's
`host_success` check. The application returned zero for a 521-byte write;
`curl_easy_pause` immediately returned `CURLE_WRITE_ERROR` (23), while the later
`CURLMSG_DONE` message reported zero. Accepted bytes were zero and publication
was refused. The initial source, failed observation, and correction are retained
so an instrument error is not silently relabeled as a passing initial run.
The [source delta](raw/reentrant-publication-1000-1/error-channel-correction.patch)
and hashes allow reconstruction of the initial source from the corrected tree.

[observed] libcurl documents that unpause can synchronously invoke the write
callback before returning, and that a short callback return reports a write
error. Sources: [curl_easy_pause](https://curl.se/libcurl/c/curl_easy_pause.html)
and [CURLOPT_WRITEFUNCTION](https://curl.se/libcurl/c/CURLOPT_WRITEFUNCTION.html).
The experiment must preserve both the immediate API result and the separate
completion result; it cannot infer that the latter repeats an earlier error.
In the [versioned implementation](https://github.com/curl/curl/blob/curl-8_5_0/lib/easy.c#L1015-L1019),
unpause directly returns the replay error. The corrected oracle requires exactly
23 at that synchronous boundary, zero accepted bytes, and no publication. It
separately permits only 0 or 23 for the later retirement notification and checks
that the adapter retains the earlier error. It does not accept a generic
transport failure as evidence of correct callback refusal.

[observed] The fresh corrected run passes all seven candidate schedules and all
five controls, with no sanitizer diagnostic, timeout, or unreaped child. Its
raw refusal results are again immediate 23, completion 0, and preserved
host-visible error 23. All successful transfers accept the exact 521-byte body;
the refusal accepts none. Source bytes on the measurement hosts match the
local source recorded for review.

| Candidate schedule | Observed publication outcome |
|---|---|
| Unchanged input | Publishes result 70 at revision 41, generation 101 |
| Edit during callback | Refuses after revision advances to 42 |
| Edit then undo to the original value | Refuses at revision 43 despite value equality |
| Close during callback | Refuses the closed registration |
| Close/reopen the same slot | Refuses generation 101's result in generation 102 |
| State changes while host completion is paused | Refuses the already-stale result |
| Synchronous callback refusal | Returns zero to the host, preserves write error 23, publishes nothing |

[observed] Four broken publication variants respectively omit the post-callback
check, compare values only, omit the closed check, and omit the registration
generation check. Each publishes an invalid result and triggers its designated
oracle violation. The fifth variant queues the value callback, fabricates a
successful byte count, and runs the refusal after returning to curl. It accepts
all 521 bytes and reports host success; the oracle catches all four designated
violations: synchronous ordering, decision/return mismatch, accepted payload,
and missing synchronous host refusal. This demonstrates why merely avoiding a
stale write is insufficient for a value-returning callback.

[inferred] A final conditional check/install works here because it runs on one
native thread with no intervening callback, foreign call, or competing writer.
The named trace verifies that real application entry and return occur while
`curl_easy_pause` is still on the stack. This establishes the counterexample
and one bounded remedy for this host; it does not make arbitrary reentrant
foreign functions safe. See the [lane contract](reentrant_publication/README.md).

<a id="implications-for-the-next-fire-design-pass"></a>

## Implications for the next Laser design pass

[inferred] Carry these bounded cases into the existing language and adapter
proposals, without claiming they select language syntax or the enforcement layer:

1. Give close two separately observable obligations: detach application captures
   and preserve host-owned backing until retirement. Exercise real cycles and
   already-running callbacks, including cancellation/refusal and stale exit.
2. Validate revision, open state, and registration generation after any foreign
   call that can reenter. Check and install together under an explicit
   serialization contract. Equal application values do not imply equal revisions.
3. Preserve a value-returning callback's synchronous result. An adapter must not
   fabricate success and queue the decision, or overwrite an immediate failure
   with a later successful completion notification.

[inferred] These are surrogate protocol observations. Laser positive/negative
programs, product adapters, repair tasks, costs, and broader graph patterns
remain untested. The reentry lane uses one native thread and a callback-free
final check/install section; it does not establish cross-thread atomicity.
Its application state is embedded in its operation, so it does not itself
measure capture release. The two follow-ups do not constitute a full product
combining capture graphs, reentry, asynchronous queries, and durable publication.
Prior panel disagreement remains recorded in
[LLP 0001.015 §8](../../llp/0001.015-cross-workload-contracts.rfc.md#8-review-and-disposition).

## Runner supervision correction

[observed] The outer recording driver originally imposed a 300-second deadline
and could kill the Python lane runner while that runner still owned a native
child. None of the measured runs reached this deadline, but that path could
orphan a child. The [correction](raw/followup-supervisor-correction.patch) removes
the competing outer kill. Each lane retains its direct-child timeout, kill,
and reap logic; the harness-tracked recording parent waits for lane cleanup.
There is no aggregate deadline now. This is not a general descendant supervisor
or protection against an externally killed lane.

[observed] Both full suites were rerun on their assigned Hetzners with the
corrected supervisor; candidate and control outcomes are unchanged. The
[focused audit](watchdog_audit.py) also launches a deliberately stuck direct
child through each lane's actual runner, forces its watchdog to fire, and checks
that the child was killed and already reaped. Both
[capture](raw/capture-release-450a-2/watchdog-audit.json) and
[reentry](raw/reentrant-publication-1000-3/watchdog-audit.json) audits pass.
They verify direct-child cleanup, not arbitrary compiler descendants. Final
remote hashes match local source. No native experiment or semantic oracle
changed in this supervision correction.

## Review and verification

[observed] Two independent code/evidence families reviewed the same frozen
base and correction. [Sol](../../llp/reviews/0001.015-followups.code-sol.md)
identified the outer-timeout defect; its
[delta review](../../llp/reviews/0001.015-followups.code-delta-sol.md) confirms
the correction and finds no new material issue.
[Grok](../../llp/reviews/0001.015-followups.code-grok.md) found no material
issue in the original experiment packet, and its
[delta review](../../llp/reviews/0001.015-followups.code-delta-grok.md) finds
none in the corrected supervisor, audit, rerun evidence, or bounded claims.
Actual responses, input hashes, review scope, and parent adjudication are
preserved in the [disposition](../../llp/reviews/0001.015-followups.code-disposition.md).
Neither family received the other's findings. No human ratification follows.

[observed] The [integrity audit](raw/followup-evidence-audit.json) verifies final
remote/local source identity and exact reconstruction of the initial source
trees from the saved corrections. Targeted Markdown links and source/document
whitespace checks pass. `npm run check` passes budgets, all 22 regression tests,
issue formatting, and LLP references/metadata. An earlier check encountered two
unrelated vendored MoonBit reference errors; they were absent on the successful
rerun without changes to those files by this work. No new check or gate was added.
