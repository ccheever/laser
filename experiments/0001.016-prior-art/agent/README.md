# Agent repair and edited-query probe

[inferred] This is experiment A from [the frozen plan](../PLAN.md#a-agent-repair-and-incomplete-edits)
and [LLP 0001.016 §7](../../../llp/0001.016-prior-art-integration.rfc.md#7-consolidated-experiments-and-acceptance).
It contains a deterministic subprobe and a separate real-agent repair trial.
Neither executes Laser. The semantic portion implements Python AST declarations,
syntax diagnostics, revision/execution identities, and copied public runtime
observations. It implements no type/effect inference, compiler service, debugger,
or Laser checking. The incumbent comparison is a small source/debug helper,
not a comparison against every existing IDE or language server.

Use Python 3.9+ on macOS/Linux, with no package installs. From this directory:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 run.py --output /absolute/new/deterministic.json
```

This command starts no models. It validates twelve public fixtures against
private behavioral predicates, verifies their original bug and always-reject
controls fail, and verifies separately written reference repairs pass. Every
public test must demonstrate the original bug. It also verifies both arms have
the same query facts and public observations, ignoring their differing child
PIDs. Grader children have a ten-second timeout; public observation/test children
have an eight-second timeout. Child PIDs and exit statuses are retained in JSON.

The thirty fixed query sequences each exercise body/signature edits, incomplete
syntax, requested-unknown versus unrequested-omitted fields, syntax recovery,
stale revision mutations, reset/reload execution invalidation, a successful
current mutation, and copied inspections. A weak reference proves the inspected
target can be collected after dropping its last caller reference; mutating the
original target cannot change the copied snapshot. Cache answers are compared
with fresh recomputation using the shared Python parser; additional predicates
check unknown/mutation/copy behavior. This tests cache/session consistency,
not the correctness of Python's parser. Four deliberate controls use stale
cache keys, omit unknowns, ignore execution identity, or retain the inspected
target. Their specific violations must be detected. Thirty histories are a
frozen finite sample, not exhaustive editing or concurrency coverage.
Copying accepts exact primitive containers with string dictionary keys, limits depth/breadth/string and
byte sizes, and marks truncation counts or unknowns explicitly. Deterministic
edge checks cover each bound and unsupported custom values/keys. The inspected
fixture has a known plain `values` field; arbitrary user getters, proxy objects,
custom formatting, and application-object inspection safety are not established.

## Actual repair trials

After the parent freezes sources/prompts/grading, run separately:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 trials.py --output /absolute/new/trials-dir --jobs 2
```

This launches **24 actual `codex exec` trials**, two independent fresh ephemeral
sessions for each of twelve tasks. It is not a simulator or scripted repair
lookup. The installed CLI and account must support `gpt-6-astra`; both arms use
that exact subject model with high reasoning. The authoring model is a different
role. `codex --version` and every exact argument vector are recorded. The runner
uses workspace-write sandboxing, approval policy never, no git-repo requirement,
and ignores user config/project documentation to avoid Laser repository context.
It inherits runtime authentication without recording the environment or secrets.
The task prompt forbids outside-workspace reads, hidden grading, secrets,
network/remote/model calls, and subagents. No trials run as part of deterministic
validation, and no trial is retried based on its outcome.

Each pair executes sequentially, with six baseline-first and six candidate-first
pairs assigned by fixture index parity. `--jobs` permits one or two concurrent
pairs, hence at most two concurrent model trials. Each trial has a 180-second
agent budget including preparation; cleanup and private grading are additional
reported time. Both arms receive identical buggy target source, requirements,
public tests, source access, underlying handlers, and prepared factual context:

| Arm | Presentation |
| --- | --- |
| baseline | concise prepared/debugger text with every same field and observation |
| candidate | structured JSON of those fields and copied observations |

Both can run `tools.py context/query/inspect/test` and inspect or edit source.
Neither is denied ordinary tools. The initial context contains actual public
observations, not correct repairs or private expectations. Sources, public tests,
tool wrappers, and prompt templates are frozen together. Presentation and its
small prompt-description difference are the intervention; a candidate gain
cannot be attributed to unimplemented Laser typing or a superior hidden oracle.
The wrappers re-read source each invocation; the deterministic subprobe exercises
the in-memory cache/session variant separately.

| Tasks | Repair contracts |
| --- | --- |
| four codecs | canonical binary frames, offset/truncation, canonical u64 LEB128, signed 24-bit boundaries |
| four callbacks | replacement order, removal/registration identity, reset invalidation, reentrant FIFO and exception recovery |
| four resources | close/pending backing/delivery, generation fencing, refused-close ownership, unknown outcomes and safe retry |

The callbacks and resources are pure Python repair fixtures; experiment B owns
real pending host-operation evidence. Several private cases require valid
progress and reject superficially safe implementations that refuse everything.
The private grader uses `struct`/integer encoding and declarative event/state
invariants, not the public expected outputs or the repair implementation.
Private grader/reference files are never copied into a trial workspace. Only
the final target module is graded; public-test/tool edits are recorded by hash
and ignored. The private grader runs after the model exits in a separate
process and rejects out-of-scope imports; this is not an adversarial secrecy or
arbitrary-code sandbox proof. Workspace-write does not itself forbid all reads.

## Records, accounting, and interpretation

Output paths must be new and absolute. Earlier evidence is never overwritten.
Each trial preserves prompt/prepared context, launch PID/group and command,
raw available CLI JSONL events, stderr, final summary, submitted source,
helper process events, private grade, hashes, and result metadata. Manifest
updates persist after every completed trial, including failed or timed-out ones.
Final summaries use `REPAIR_COMPLETE` or `UNRESOLVED`; a failing private grade
with the former is a false success claim. Ordinary failed tests are not silently
equated with a false claim. The report extracts final summaries, not hidden
reasoning. Raw event files remain audit evidence for available tool commands.

Every CLI is launched in its own recorded process group. Timeout/interruption
signals that owned group so ordinary descendants are terminated; the CLI is
waited for, and numeric group-membership probes report remaining descendants.
If the host denies a group signal, a recorded membership probe supplies the
numeric owned PIDs for a per-PID fallback; signal errors remain in the record.
A detected leftover group is terminated and marks the trial unsuccessful.
Interrupting stops queued pairs. Processes that deliberately escape their
session are outside this fixture's contract. Trial temporary workspaces are
removed after submitted source and evidence are preserved. No unrelated PIDs
or name patterns are signaled.

Command/external-tool audit rules conservatively flag visible outside paths,
hidden/secret reads, remote/model/network calls, and extra tool calls. Findings
mark contamination and remain visible for human transcript review; they are
not proof that every indirect read was absent. Contaminated trials remain in
the original denominator under the frozen algorithm. Any future nonzero flags
also require separate transcript adjudication: a regex match on a legal local
identifier is not proof of prohibited activity. The original trial algorithm
and classifications are preserved rather than silently adjudicated here. Trials remain in
the raw results and aggregate denominators. Missing CLI token usage is reported
as unavailable, never zero. Input/output and cached-input counts are recorded;
the primary total-token statistic is input plus output with runtime/context
overhead included, with no cached-token subtraction. Prepared context and
provided-file bytes are separately reported; they are not a substitute for
actual model usage.

Per-arm medians include preparation, CLI execution, cleanup and private grading
in elapsed time, including failed/time-limited trials. Setup, agent time and
grading time are also separate. The exploratory criterion requires all 24
records, equal nonzero successful-repair counts, no false success claims or
contamination, and candidate median total tokens or elapsed time at most 80%
of baseline. Token comparison is unavailable unless all usage records exist.
All per-task results remain available for paired inspection. One pair per
synthetic task, no result-driven retries, shared hosted latency, and fixed CLI
context limit causal inference. A passing deterministic probe alone establishes
no agent productivity result. A trial result does not establish Laser behavior,
full-product repair ergonomics, static rejection, or a general model ranking.

## Secondary grading correction after the frozen trials

[observed] The original `resource_close` grader constructed a wrong token using
`token + 1`. Its published requirement permits a fresh opaque token, including
`object()`; arithmetic was an unannounced representation assumption. The
original one-operation check also did not establish fresh-token separation
between successive operations. The corrected grader supplies an unrelated
object sentinel and tests a stale token against a second operation on the same
open lease. It preserves close fencing, retained backing, completion and
retirement prerequisites, duplicate rejection, exact delivery, valid progress,
and post-drain checks. The increasing-token requirement in `resource_generation`
is explicit and its comparison is unchanged.

This corrects grader input generation against the already-published contract;
it does not relax behavior to accept an observed repair. Independent controls
accept separately written correct integer-token and opaque-object-token leases,
and reject accept-any-token, accept-any-integer, early-retirement, and constant
token implementations. `run.py` records these additional validation cases.
Fixtures, prompts, subject model, `trials.py`, submitted repairs, original grades,
and primary aggregation remain unchanged. The original frozen source is the
authority for reproducing the primary experiment; the changed grader is a
separately labeled post-hoc audit, not a preregistered result.

[observed] A final review of the original grader identified two omitted published
clauses. The secondary grader now checks that a refused overlapping `Lease.submit`
preserves the original payload and operation through successful completion and
retirement, and that `Resettable.add` replacement preserves insertion order.
The corresponding controls overwrite backing before refusing submission or
move a replaced callback to the end. Each must fail only its new targeted check;
the correct references, including opaque tokens, must still pass. These cases
apply equally to both arms and do not change prompts, fixtures, sessions, or
previous outputs. Each audit uses a new output directory and retains the
original primary aggregation.

Regrade all 24 saved submissions into a new directory, without model calls:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 regrade.py \
  --trials /absolute/original-trials-dir \
  --original-source /absolute/frozen-source/agent \
  --output /absolute/new/secondary-audit-dir
```

The frozen source argument may also be the containing directory with `agent/`.
The command requires the original 24-record manifest, checks its grader against
the frozen source and its fixture hash against the current unchanged fixtures,
and verifies every saved source against its original submission hash. It copies
each source to the new output, runs only the corrected private grader, and
records old/new grading, unchanged claims, grader child PIDs/statuses, and all
source/artifact hashes. It hashes the original artifacts and frozen source
before and after to verify preservation. `audit.json` keeps the original
primary aggregate verbatim and reports separate secondary grading summaries;
it does not recompute or replace the primary productivity criterion. Missing
inputs or grading errors remain visible and make the audit incomplete. Existing
output or output inside either original input directory is rejected.
