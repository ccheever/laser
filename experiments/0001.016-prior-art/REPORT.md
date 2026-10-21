# Prior-art integration experiment results

[confirmed] ccheever, 2026-10-20 Pacific: requested running the four experiments
in [LLP 0001.016](../../llp/0001.016-prior-art-integration.rfc.md#7-consolidated-experiments-and-acceptance)
and authorized fleet use. The [plan](PLAN.md) preceded implementation and
measurement. These are bounded host/model experiments. No Laser compiler exists.

## Method and interpretation boundary

[observed] Three implementation agents produced four host/model probes.
The parent froze their source, ran them serially on the existing Hetzner
`expo-build-1000` (`expose-builder-pixel`), and retrieved raw results. The machine
has 96 logical CPUs and Python 3.12.3; other jobs were active. Each run records
versions, load, source hashes, commands, child PIDs, exit status, and whether
source changed during execution. All four deterministic probes report unchanged
source and no runner failures:
[agent-query metadata](raw/hetzner-agent-2/metadata.json),
[service metadata](raw/hetzner-service-1/metadata.json),
[replacement metadata](raw/hetzner-replacement-2/metadata.json), and
[law-model metadata](raw/hetzner-laws-1/metadata.json).

[observed] Final targeted A/C oracle checks were run on the local control
machine after fleet load increased. Their
[metadata](raw/local-final-controls-1/metadata.json) also reports unchanged
source and no runner failures. These are correctness reruns; the fleet timing
observations below remain attached to their original measured runs.

[inferred] These results concern the named Python/Node hosts, small executable
language, and finite models. They do not establish Laser's static guarantees,
generated-code speed, compiler latency, cross-target conformance, native memory
safety, or full-product fit. Model state counts and known payload bytes are
not whole-process memory bounds. Single shared-host timings are descriptive.

## A. Agent repair and incomplete edits

[observed] The [original trial manifest](raw/agent-trials-1/manifest.json)
records all 24 fresh `gpt-6-astra`, high, sessions: twelve task pairs, six in
each arm order, at most two concurrent sessions, no retries, and a 180-second
limit. Model selection followed an availability check and preceded every
fixture trial; [startup evidence](raw/preflight/local-subject.json) records
the initially unsupported CLI model. The collaboration author/reviewer model
was `gpt-6.1-sol`, a separate role. Every model process exited normally, token
usage was available for every trial, and there were no timeouts or tool-audit
flags. The [integrity audit](raw/agent-original-integrity-audit.json) verified
source/submission fingerprints, completed process cleanup, and removal of
temporary workspaces. The changed helper-event log is ordinary appended tool
instrumentation; provided source/tests/helpers otherwise remained unchanged
except for the submitted repairs.

| Recorded measure | Ordinary prepared text | Structured JSON |
|---|---:|---:|
| Original private-score passes | 11/12, with a grader defect | 12/12 |
| Secondary corrected contract audit | 12/12 | 12/12 |
| Median elapsed time | 30.23 s | 31.62 s |
| Median total input + output tokens | 52,828 | 60,790.5 |
| Median prepared-context bytes | 1,014 | 936 |

[observed] The sole original failure and false-success flag were not valid
evidence of a bad repair. The `resource_close` task permitted any fresh token;
the baseline used `object()`, while the private grader attempted `token + 1`.
That arithmetic raised before checking the contract. Independent review also
found that the single-operation grader could miss token reuse. The corrected
grader uses opaque wrong tokens and a two-operation stale-token sequence.
New controls accept correct integer and object tokens and reject accepting any
token, accepting any integer, early retirement, and constant-token reuse.

[observed] A [separate secondary audit](raw/agent-secondary-regrade-2/audit.json)
regraded the same 24 saved submissions with that correction, after outcomes
were visible. Both arms passed all twelve contracts with zero false-success
flags under the corrected tests. Only the baseline `resource_close` result
changed. No model was rerun, and hashes show that the original source snapshot,
trial artifacts, and primary aggregate were preserved. This is post-hoc evidence,
not a replacement preregistered result or an opportunity to change thresholds.
The [first corrected audit](raw/agent-secondary-regrade-1/audit.json) is also
preserved. The final audit adds published overlapping-submit refusal and
same-key callback replacement-order clauses, with matching broken controls;
these additional checks changed no submission verdict.

[observed] Candidate median time was 4.6% higher and total tokens 15.1% higher.
Elapsed time includes preparation, model execution, cleanup, and original
private grading. Subsequent audit time is separate. Token totals include the
CLI's context and cached input; cached tokens are not subtracted. The 7.7%
smaller prepared text is not total context savings. Neither the frozen primary
criterion nor the corrected behavioral interpretation supplies the required
20% time/token reduction. Single task pairs and hosted latency limit precision;
the repaired tasks also reached a correctness ceiling in the secondary audit.

[observed] The [final deterministic run](raw/local-final-controls-1/agent.json)
passed twelve fixture checks, thirty edited-query histories, four deliberately
broken query controls, seven projection bounds/type checks, two import-loader
checks, six token-representation controls, and the two additional clause
controls. The original [pre-correction run](raw/hetzner-agent-1/agent.json) and
[first corrected fleet run](raw/hetzner-agent-2/agent.json) are retained. These histories
test Python parser/cache/session consistency, incomplete syntax, explicit
unknowns, stale revision/execution rejection, and non-retaining primitive
copies. They do not implement Laser types/effects or inspect arbitrary getters.
The last fleet correctness run encountered high shared-host load (about 142/96
CPUs), so the final targeted rerun used the local machine (load about 3/10 CPUs).
Neither elapsed time is used for a performance comparison.

[inferred] Keep explicit revision/unknown/copy contracts, but claim no
productivity benefit from structured presentation alone. Both arms had the
same handlers and facts. The result does not test a real compiler semantic
service, typed task context, Pilot, or a complete product repair workload.
The audit regex can flag innocent identifiers in future trials; such flags
would require transcript adjudication, not an automatic claim of prohibited
activity. There were no flags in these 24 sessions.

[observed] [Authoring failures](raw/preflight/agent-authoring-failures.json),
[harness checks](raw/preflight/agent-harness.json), and the explicitly synthetic
[regrade infrastructure check](raw/preflight/agent-regrade-infrastructure.json)
retain preflight limitations separately from the real model results.

## B. Service lifecycle and failure

[observed] [The fleet result](raw/hetzner-service-1/service.json) passed 19
candidate cases and detected all nine deliberately unsafe controls. Both the
ordinary guarded adapter and the runtime owned-token adapter handled the same
nine operation schedules. The nineteenth candidate exercised a separate
worker/broker failure and restart. All 35 child processes were reaped; every
case ended with zero retained payload bytes, open parent mappings, descriptor
growth, and unreaped children.

[observed] The host used a real mapped backing file and child process, with
command barriers controlling completion. A refused close retained the 4,118-byte
payload while the host remained alive. Releasing/reusing it early changed the
bytes the host read, and the independent full-payload oracle detected that
control. After a committed write and disconnected result channel, the candidate
reported an unknown outcome and did not retry. The blind-retry control wrote
the effect twice. Byte copies and sink contents are recorded separately from
adapter state.

[observed] The failure fixture interrupted an application after changing one
side of a two-field invariant from `(50, 50)` to `(40, 50)`, with host work still
pending. The task-only control admitted reads and a callback through that
damaged state. The isolated worker/broker refused old-generation reads and
callbacks, retired the host operation independently, and executed a fresh
callback after restart with `(50, 50)` state. This is a simulated Laser trap
using process exit and a declared host contract, not an unsafe native fault test.

[inferred] The result supports explicit retirement, uncertain outcomes, and
failure-domain ownership. It does **not** demonstrate that dedicated protocol
syntax is necessary: both ordinary guards and runtime owned transitions passed.
Static exclusion and agent repair cost remain separate questions. The complete
[service method and limitations](service/README.md) include the actual trusted
host assumptions and resource accounting boundary.

## C. Interfaces and replacement

[observed] [The primary measured fleet result](raw/hetzner-replacement-2/replacement.json) covers
30 frozen sequences with seven revisions each: 210 revisions and 1,680 module
checks per cache arm. A separately written fresh Node tokenizer/interpreter
checks a Python arithmetic compiler/cache. The candidate had zero oracle
mismatches. Omitting interface, body, layout, dispatch, test, or retained-state
identity produced 30, 30, 27, 90, 60, and 90 mismatches respectively. These are
dependencies of the small fixture language, not a complete Laser dependency set.
The layout control's three nondistinguishing sequences use equal values in
the swapped slots. Its other 27 mismatches reject the control; the report does
not claim every sequence distinguishes every omitted dependency.

[observed] Warm execution reused 1,380 interface entries, 1,320 executables,
1,290 test entries, and 1,380 state admissions. The candidate retained at most
32 entries and 2,541 bytes of serialized artifacts/key bytes in this corpus;
all entry weak references and cache entries drained to zero. Warm median time
was about 0.227 ms versus 0.588 ms with an empty Python cache. Warm p95 was about
0.639 ms versus 0.628 ms cold. The independent Node interpreter does different
work and is not an equivalent speed baseline. No Laser speedup follows.

[observed] The Node replacement extension ran ten candidate cases and six
broken cases three times each: 48 trials, with all 126 domain/producer child
processes reaped. It held a real stdout-pipe callback pending across replacement
using explicit IPC barriers. Candidate construction/migration threw after
mutation. Separate candidate processes preserved old callable state; shared
domain candidates required a fresh restart. Unsafe shared continuation, stale
entry, early retirement, duplicate delivery, and incompatible activation all
failed the independent host-history oracle. A live-current callback and refused
replacement still delivered correctly, so refusal alone could not pass.

[observed] Replacement/reset/migration pauses were roughly 26.4–30.5 ms at the
median across three samples per case, including process startup and publication
but excluding deliberately held completion drain. This is a standalone Node
extension of the earlier runtime question; it does not rerun wasmi, QuickJS,
browser hosts, native retained pointers, or the original five-engine comparison.
The [replacement README](replacement/README.md) records this substitution.

[observed] Independent review found a supervisor shutdown race: a resumed trial
could spawn a replacement after cleanup had collected its child list. The
[patch](raw/replacement-termination-fix.patch) fences spawning synchronously,
aborts the active trial, and waits for all registered children. The final fleet
run adds a SIGTERM check at a held post-mutation reply. It aborted with
`HostStopped`, reaped both children, spawned no restart, and exited with handled
status 143. The [first normal run](raw/hetzner-replacement-1/replacement.json)
remains preserved; its normal-case observations passed before the cleanup fix.

[observed] The first local termination test addressed a Volta launcher instead
of its actual Node process. Its [failure](raw/preflight/replacement-launcher-failure.json)
and [manual cleanup chronology](raw/preflight/replacement-launcher-cleanup.json)
are retained, including the unavailable exit status of the reparented host.
The corrected test uses Node's actual executable path. This was an instrument
fix; no cache or replacement oracle was weakened.

[observed] The [final correctness run](raw/local-final-controls-1/replacement.json)
also requires the candidate's recorded pre-trap mutation explicitly: `count`
is 999, with `total` initialized to 6 for migration. Nine copies of valid
traces with those fields removed failed only the intended predicate. Actual
candidate traces, normal controls, and shutdown checks still passed. This
[oracle delta](raw/replacement-mutation-evidence.patch) changed no runtime,
fixture, or cache source. It adds no new timing comparison.

[inferred] Retain separate interface, executable, test, and state dependencies.
Qualify pre-publication recovery by candidate isolation, and keep old code and
completion ownership until drain. The experiment supports these contracts;
it selects neither a Laser ABI nor an execution engine.

## D. Reactive and replicated laws

[observed] [The fleet result](raw/hetzner-laws-1/laws.json) passed its candidates,
progress fixtures, and all fourteen deliberate controls. The reaction and
threshold graphs were fully explored within the stated finite domains:

| Model | States | Transitions | Boundary |
|---|---:|---:|---|
| Two-registration reactions | 24,208 | 435,744 | Two generations, four admitted operations, bounded queue, two callback modes |
| Three-replica threshold | 4,096 | 73,728 | Four facts, threshold three, union/duplicate delivery, no membership change |
| One recipient's completeness | 40 | 360 | Two fixed authoritative membership epochs and declared producer lengths |
| Unsafe admin removals | 14 | Recorded in raw result | Two administrators and two origins |
| Coordinated admin removals | 9 | Recorded in raw result | Serialized reachable authority and replica synchronization |

[observed] The completeness model additionally derives an exact independent
three-recipient product of 64,000 states and 1,728,000 transitions. That product
was factored, not materialized and traversed. It is separate from the threshold
merge model: the experiment does not establish a combined gossip/membership/
completeness protocol. The distinction and independence assumptions are part
of the [law-model method](laws/README.md).

[observed] Counterexamples caught false-as-absent, missing reset, stale/closed
callbacks, wrong ordering, early retirement, duplicate-count inflation,
unknown relabelled as false, seals accepted before data, missing producers,
and stale epochs. Concurrent individually valid removals converged to zero
administrators in the unsafe control. The coordinated candidate accepted one
removal and refused the last-admin removal in both request orders; an all-refuse
control failed the progress fixture.

[inferred] Keep presence, completeness, and invariant preservation explicit in
libraries. These results do not justify a global synchronous runtime or a
coordination-free distributed compiler. Progress remains conditional on the
named input/delivery/authority assumptions; finite-state exploration is not an
unbounded liveness or Laser-lowering proof.

[observed] A local preflight encountered Python 3.9's lack of `int.bit_count`.
Equivalent portable cardinality operations fixed the harness before source
freeze, without changing its oracle. The
[initial failure](raw/preflight/laws-python39-compatibility.json) is preserved.

## Reproduction and review

[inferred] On an already provisioned POSIX host with Python 3.9+ and Node 20+,
run the deterministic probes with a new absolute evidence directory:

```sh
python3 experiments/0001.016-prior-art/run.py --output /absolute/new/evidence
```

[observed] The recorded fleet runs selected one probe at a time with
`--lanes agent`, `--lanes service`, `--lanes replacement`, and `--lanes laws`.
No package or host
service was installed, no repository was cloned, and no production data was
used. Experiment code and evidence are outside the repository's normal gate.

[inferred] New real-model trials require a configured CLI/account and are
separate from deterministic checks:

```sh
python3 experiments/0001.016-prior-art/agent/trials.py --output /absolute/new/trials --jobs 2
```

[observed] Current source includes the corrected grader. For reproducible
secondary audits of the recorded submissions, the exact original Python source
is preserved under `raw/agent-original-source/`, with
[verified provenance](raw/agent-original-source.provenance.json). Run the current
`agent/regrade.py` with absolute `--trials` pointing to `raw/agent-trials-1`,
`--original-source` pointing to `raw/agent-original-source`, and `--output`
pointing to a new directory. This starts no model sessions. Original primary
grades, prompts, transcripts, submissions, and thresholds remain unchanged.

[observed] Independent `gpt-6.1-sol` xhigh and Grok 4.7 xhigh reviews used the
[orchestrate workflow](../../.agents/skills/orchestrate/SKILL.md), with neither
family shown the other's findings. The actual received responses and delivery
limits are recorded in the [Codex](../../llp/reviews/0001.016-prior-art-experiments.code-sol.md)
and [Grok](../../llp/reviews/0001.016-prior-art-experiments.code-grok.md) artifacts.
Frozen inputs cover [B/C/D](../../llp/reviews/0001.016-prior-art-experiments.code-bcd-input.md),
[A and revised C](../../llp/reviews/0001.016-prior-art-experiments.code-ac-input.md),
[A's corrected grader and outcomes](../../llp/reviews/0001.016-prior-art-experiments.results-a-input.md),
and the [final targeted delta](../../llp/reviews/0001.016-prior-art-experiments.final-input.md).
Each has an accompanying hash manifest. A cancelled CLI invocation returning
only an opening sentence is not counted as a substantive review; resumed
responses and repaired truncation gaps are identified explicitly.

[inferred] Review findings led to the shutdown fence, stronger token and
published-clause checks, and explicit mutation evidence. Equal-value layout
fixtures were retained because the control was already detected and no
every-sequence claim was made. Regex flags remain conservative audit leads,
with no affected trial here. These are bounded experimental results, not
acceptance of a language feature, whole-contract proofs, or human ratification.

[observed] Final targeted delta reviews reported no material findings within
their stated scopes. `npm run check` passed in 3.06 seconds: 22 caps regression
tests, issue formatting, and LLP metadata/reference validation (114 documents,
60 references, zero errors or unchecked references). The working set remains
15 documents. No compiler build or new CI gate was invented for these probes.
