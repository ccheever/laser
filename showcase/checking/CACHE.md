# Declaration replay cache

[observed] Lane sc-ck1d, Studio B, 2026-11-02. Start 16:18:18 UTC;
hard stop 20:18:18 UTC. The deliverables are `ReplayCache.lean`, `replay-cache`
(Python 3, standard library), and `cache-trust.py`. No validator sources,
Lake builds, network, remote commands, agents, commits or stashes are used.
The root `/raw/` ignore rule covers all raw data and the cache.

[observed] Governing context: [LLP 0010.002 §2 and stage 1d](../../llp/0010.002-cheap-checking.plan.md#2-choices),
[PROFILE.md](PROFILE.md), repository rules, root LLP, `llp-orient` and `style`.
Foundation is empty. This is the explicitly requested measurement tool, not
a new gate or a change to merge-time fresh replay. The strengthened key,
writer, audit and trust-test requirements come from the lane brief.

[observed] Warm new-image wall seconds at N=1/4/8 are **313.331 / 178.114 /
152.655 for LZ4** and **2,020.520 / 758.491 / 738.023 for S3**, including all
measured startup, hashing, audit, scheduling and shutdown. N=1 declaration
critical paths are **15.167 s / 77.216 s**, against serial sums **191.502 s /
1,762.240 s**. Required trust tests passed. The S3 N=8 row uses the 128 GB
worker-memory policy described below; it admitted four simultaneous heavy
checks. These are actual current-image selection replays, not new proof builds.

## Key and cache record

[observed] Each run imports the built target, exports its declaration inventory,
and recomputes every content digest and dependency key. There is no reusable
inventory/hashing/audit cache. Safe, non-partial constants are replayed, matching
`Lean.Replay`'s scope; unsafe/partial constants have no acceptance entries.
A reference from a checked unit to a skipped or absent constant fails closed.

[observed] A constant's content digest is SHA-256 of a canonical JSON array
containing its kind, structural name, ordered universe parameter names,
expression digest for its type, and its value where present. Definitions also
include kernel reducibility hints and safety; axioms/opaque/inductive/generated
records include their safety flags. Inductives include all their metadata;
constructors include parent/index/parameter/field counts; recursors include
all metadata and every reduction rule's constructor, field count and RHS.
Quotient kinds are explicit. Definition/theorem `all` lists are omitted because
Lean documents them as elaborator bookkeeping unused by the kernel.

[observed] Names are arrays of tagged string/numeric components, preserving
numeric components and hygiene without `String.toName`. Expressions use a
Merkle serialization: tag plus scalar fields plus child SHA-256 digests;
universes use tagged structural arrays. Natural literals use decimal strings.
Metadata, binder names/annotations and the elaborator's let `nondep` flag are
omitted as kernel-irrelevant. JSON is UTF-8 with ASCII escaping, sorted object
keys, compact separators and arbitrary-precision integers. The hashes have
domain tags. Export node numbers are replaced by child digests before hashing,
so allocation/sharing/traversal order does not enter a key. `Expr.hash` only
selects hash-map buckets; `ExprStructEq` checks structural equality and no
64-bit hash is used as a cache key.

[observed] A mutual inductive block, its constructors and its recursors form
one indivisible scheduling/cache unit. Its unit key covers the sorted names
and content digests of **every member**, the sorted reference-name/key pairs
for every reference outside the block, and toolchain identity. Each member's
individual constant key is SHA-256 of its content digest and the unit key.
References to a constructor or recursor therefore inherit the whole block key.
The four quotient primitives similarly form one kernel operation. Other
constants are individual declaration units.

[observed] Toolchain identity includes `Lean.versionString` and SHA-256 of the
actual running Lean executable (`IO.appPath`), plus the two tool source hashes
and a normally empty, explicitly recorded identity-test salt. Imported file
paths, module names and timestamps do not replace declaration content hashes.
Explicit references include types, opaque bodies, projections and recursor
RHSs. Quotient installation additionally depends on `Eq`. String literals
add `String.ofList` and `Char.ofNat`: the minimal-environment trial demonstrated
that explicit `FoldConsts` references alone omit prerequisites of the kernel's
string-literal expansion.

[observed] `raw/ck1d/cache/entries.sqlite3` stores one acceptance record per
unit key, containing its key, members, schema, run ID, UTC time, worker,
kernel duration, toolchain and `accepted_by = addDeclCore`. Its HMAC-SHA-256 is
computed with the tool-created, mode-0600 secret `raw/ck1d/cache-auth.key`,
which is outside the entry database. Lookup checks the HMAC and all expected
identity/key/member fields. MAC/field mismatches are misses; unreadable or
structurally invalid database data can abort the run, never produce a hit. Inserts are transactional
and committed every 128 acceptances and on shutdown. A failed declaration
never enters this write path. Earlier successfully checked declarations may
remain cached when a later declaration fails.

[inferred] Collision resistance follows from SHA-256's usual assumption,
domain separation and the injective tagged serialization. The HMAC prevents
trusting damaged or edited records without possession of the local secret.
This is a local prior-acceptance cache: the tool, Python, Lean/kernel, filesystem
permissions and authentication secret are trusted. A hostile writer able to
replace the executable or secret is outside this local-cache trust boundary;
these records are not portable proof certificates.

## Worker scheme and soundness

[observed] The Python scheduler has one dependency DAG and N persistent,
single-threaded Lean worker processes, each under its own required guard.
Workers import the same built input closure to obtain `ConstantInfo`, then
start their **checking** environment with `mkEmptyEnvironment`. The imported
environment is never used as the checking environment. Exact printed names
are mapped back to their original `Name` objects, with ambiguity rejected.

[observed] A hit is released only after all its dependency units are released.
A miss is dispatched only after all its dependency units are released. Before
a worker checks a miss, the scheduler sends the transitively required released
units absent from that worker, in dependency order. The worker installs only
these accepted/hit dependencies with `addDeclWithoutChecking`, then calls
`addDeclCore 0 0` on the one miss. It reconstructs mutual inductive declarations
and compares every imported constructor, recursor and inductive record with
the kernel-generated result; quotient records are compared too. Only the
successful checked response authorizes a signed cache write. Export is
read-only, and there is no arbitrary unchecked-populate mode.

[inferred] Induct on the dependency DAG. A cache hit witnesses prior kernel
acceptance of exactly the current declaration/block, toolchain and transitive
keys. A checked miss has only such hits or already accepted current-run units
in its dependency environment. Installing those exact dependencies preserves
the kernel's assumptions. Its `addDeclCore` success extends the induction;
copying this accepted declaration to another worker preserves the same
assumptions. Independent declarations may finish in either order. Generated
constructor/recursor comparison prevents trusting an olean's fabricated
eliminator instead of the kernel's generated eliminator. This argument assumes
the built input files remain unchanged while the workers import them; the
experiment records input file hashes and timestamps. It does not harden input
imports against a hostile concurrent filesystem writer.

[observed] Scheduling prioritizes estimated downstream kernel work, using the
stage-0 declaration profiles when available. N is the number of actual kernel
worker processes. A conservative 128 GB aggregate worker-memory admission
budget reserves 67 GB for the contract, 28 GB for historically heavy Validator
proofs, and 3 GB otherwise, accounting for retained worker RSS. Each worker
also has `LEAN_GUARD_GB=90`. Large checks may leave some of eight workers idle;
N=8 is not a claim of eight simultaneous 28 GB jobs beside a 100 GB side build.
A sampled aggregate overrun greater than 10% aborts only this lane's workers.

## Audit on every check

[observed] Every measured run rescans all imported constants for `sorryAx`,
`Lean.ofReduceBool`, `implemented_by` and `extern`, then traverses the complete
reference closure of every safe project declaration, including imported fixed
proofs. Axioms in that closure must be exactly a subset of `propext`,
`Classical.choice`, `Quot.sound`. Reachable unsafe/partial/forbidden declarations
and project implementation overrides reject the run before cache writes.
`audit.json` lists **all** imported implementation flags and the flags actually
in the checked closure. Toolchain extern/implemented-by flags remain visible;
these ordinary runtime implementations do not replace kernel checking.
Unused toolchain axiom declarations are inventory flags, not assumptions of
the project's proofs. Explicit `--root` is available for small trust probes.

[observed] All twelve primary rows use the delivered checking sources, the
full-project audit and independent 0.25-second sampler. LZ4 audits reach
16,353 constants from 11,275 project roots; S3 audits reach 48,884 constants
from 33,968 project roots. Every warm audit matches its target's cold audit.
Both report only the three standard axioms, with no project violations.
Toolchain implementation flags remain visible: 97 in LZ4's reachable closure
and 290 in S3's. Raw metadata pins both tool source hashes for every row.

## Trust tests

[observed] `python3 showcase/checking/cache-trust.py --tag trust-final` passed
with the delivered checking implementation. Tiny fixture oleans are produced
by guarded `lake env lean -o` commands under `raw/ck1d/trust-final-fixtures/`;
no validator file or existing olean is rebuilt. Full evidence is in
`raw/ck1d/trust-final-results.json` and each `trust-final-*/` directory.

| Real-run test | Observed result |
|---|---|
| Cold fixture / all-hit repeat | 2,004 kernel acceptance units / 2,004 hits, zero misses |
| Change a record's run field, retain its old MAC | Bad authentication; exactly one miss and one new kernel acceptance |
| Put another valid signed record under the expected key | Bad record/key; exactly one miss and one new kernel acceptance |
| Change `dep : Nat := 1` to `2`, rebuild only the raw fixture | Exactly `dep`, `mid`, `last`, `leaf` change keys and miss; all other keys stay identical |
| Perturb toolchain identity | Zero hits, 2,004 misses and checks |
| All-hit audit | Fresh export/traversal; same 352-constant closure and report as cold |
| Reachable `sorryAx`, `Lean.ofReduceBool`, project `extern`, project `implemented_by` | All four reject before any cache write |

[observed] The toolchain test performs an explicit identity-salt change while
using the same installed Lean, rather than claiming a second compiler binary
was installed. This exercises the exact identity field hashed into every key.
The native-axiom probe introduces a forbidden `Lean.ofReduceBool`-named axiom
in the tiny fixture; it does not invoke native reduction in any validator.

## Measurement method

[observed] All numbers are actual subprocess measurements on this worktree's
built `validator/` (S3) and `validator-lz4w/` (LZ4) oleans. `--cold` forces every
eligible unit to miss and be checked, including toolchain libraries; it does
not flush the OS filesystem cache. Warm runs force misses for exactly the
selection's matched eligible units, without changing any term or key and
without expanding that selection. Unselected declarations must be authentic
hits. This models a new image's recheck selection, not construction of a
second image. Actual dependency-value invalidation is tested separately.

[observed] LZ4 uses the requested conservative module/prefix selection
`showcase/checking/lz4-image.selection`; S3 uses the 938-addition stage-0
`raw/cc0b/s3-marginal.selection`. These are different reuse boundaries and
are named explicitly rather than silently replacing LZ4's selection with
its smaller reverse-dependency marginal selection.

[observed] Wall time starts before worker launch and ends after worker exit
and cache commit, covering elaboration of the checking tool, imports,
canonical export, hashing, audit, lookups, scheduling, dependency insertion,
kernel work, record signing/writing and shutdown. Kernel seconds sum only
miss `addDeclCore` calls. Critical path sums those measured miss durations
along the actual declaration-unit DAG, with hits at zero; the serial sum is
the kernel-seconds column. It excludes scheduling/import/hash/audit costs and
is a lower bound, not an end-to-end prediction. Every run's raw `graph.json`
and `events.jsonl` retain the inputs for recalculation.

[observed] Per-worker peak RSS is the larger of libproc samples and wait4's
lifetime maximum for the guarded command. Total RSS is the largest concurrent
sample of all worker process trees plus the Python coordinator; it is not the
sum of non-simultaneous per-worker maxima. The final sampler runs every 0.25 s;
very short peaks can fall between samples. GB means 10⁹ bytes. `LAKE_JOBS=1`
and `LEAN_NUM_THREADS=1` are set for every Lean invocation. Every row records
start/end `uptime`, full side-build progress and its log tail in `meta.json`.
The compact table below shows each row's start load and last progress marker;
that marker is evidence of the side build's reported state, not a process probe.

<!-- MEASUREMENTS -->

[observed] Completed actual runs; update 19:46:03 UTC. All completed rows exited 0.

| Target / run | N | Wall s | Kernel sum s | Critical path s | Worker peaks GB (worker order) | Concurrent total GB | Misses / hits |
|---|---:|---:|---:|---:|---|---:|---|
| `lz4-p1-final` | 1 | 571.232 | 432.529 | 191.799 | 65.076 | 67.580 | 124,685 / 0 |
| `lz4-p4` | 4 | 311.463 | 455.399 | 192.953 | 2.427, 3.344, 2.294, 64.780 | 75.449 | 124,685 / 0 |
| `s3-p1` | 1 | 3301.108 | 3049.371 | 364.490 | 66.427 | 70.243 | 229,751 / 0 |
| `s3-p4` | 4 | 1176.174 | 3385.143 | 415.741 | 4.574, 24.338, 26.031, 65.768 | 124.776 | 229,751 / 0 |
| `lz4-w1` | 1 | 313.331 | 191.502 | 15.167 | 3.370 | 5.883 | 4,570 / 120,115 |
| `lz4-w2` | 2 | 222.917 | 200.347 | 15.335 | 2.427, 3.236 | 8.240 | 4,570 / 120,115 |
| `lz4-w4` | 4 | 178.114 | 219.293 | 16.502 | 2.401, 2.175, 3.226, 2.247 | 12.818 | 4,570 / 120,115 |
| `lz4-w8` | 8 | 152.655 | 234.729 | 17.286 | 2.470, 2.123, 2.121, 2.131, 2.191, 3.220, 2.180, 2.156 | 21.723 | 4,570 / 120,115 |
| `s3-w1` | 1 | 2020.520 | 1762.240 | 77.216 | 26.681 | 30.824 | 938 / 228,813 |
| `s3-w2` | 2 | 1173.522 | 1853.117 | 78.997 | 25.200, 25.977 | 55.342 | 938 / 228,813 |
| `s3-w4` | 4 | 758.491 | 1986.267 | 87.059 | 26.643, 24.504, 24.501, 16.115 | 95.826 | 938 / 228,813 |
| `s3-w8` | 8 | 738.023 | 1977.756 | 87.965 | 25.198, 25.931, 24.503, 2.630, 21.799, 2.624, 2.610, 2.709 | 112.636 | 938 / 228,813 |

[observed] Per-row load and side-build ledger (full start/end snapshots and log tails are retained in each row’s `meta.json`):

| Tag | UTC start | Start uptime | Last side-build progress marker |
|---|---|---|---|
| `lz4-p1-final` | 2026-11-02T19:34:39.641897+00:00 | 11:34  8 users, load averages: 5.65 5.04 5.42 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| `lz4-p4` | 2026-11-02T16:42:01.280855+00:00 | 8:42  8 users, load averages: 4.83 4.88 3.97 | 14:31:04 start validator-clean |
| `s3-p1` | 2026-11-02T16:47:13.196226+00:00 | 8:47  8 users, load averages: 3.69 4.47 4.06 | 14:31:04 start validator-clean |
| `s3-p4` | 2026-11-02T17:42:15.225198+00:00 | 9:42  8 users, load averages: 4.74 4.31 4.24 | 17:26:12 start validator-tune |
| `lz4-w1` | 2026-11-02T19:20:06.014189+00:00 | 11:20  8 users, load averages: 5.92 6.51 6.49 | 19:02:20 start validator-s6final |
| `lz4-w2` | 2026-11-02T19:25:19.831907+00:00 | 11:25  8 users, load averages: 4.17 5.33 5.98 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| `lz4-w4` | 2026-11-02T19:29:03.207160+00:00 | 11:29  8 users, load averages: 4.62 4.90 5.63 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| `lz4-w8` | 2026-11-02T19:32:01.803779+00:00 | 11:32  8 users, load averages: 5.86 5.02 5.51 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| `s3-w1` | 2026-11-02T18:01:52.158693+00:00 | 10:01  8 users, load averages: 6.93 6.41 5.91 | 17:26:12 start validator-tune |
| `s3-w2` | 2026-11-02T18:35:33.503074+00:00 | 10:35  8 users, load averages: 5.73 5.03 4.84 | 17:26:12 start validator-tune |
| `s3-w4` | 2026-11-02T18:55:07.894761+00:00 | 10:55  8 users, load averages: 7.73 7.78 6.18 | 18:45:44 start validator-s6 |
| `s3-w8` | 2026-11-02T19:07:47.209987+00:00 | 11:07  8 users, load averages: 7.95 7.27 6.57 | 19:02:20 start validator-s6final |

[observed] Measured phase costs (wall also includes graph artifact output, priority setup, cache commit and worker shutdown outside these phase timers):

| Tag | Import + canonical export s | Hash + graph + audit + cache lookup s | Scheduling s |
|---|---:|---:|---:|
| `lz4-p1-final` | 52.270 | 67.491 | 449.545 |
| `lz4-p4` | 50.227 | 65.196 | 193.552 |
| `s3-p1` | 106.559 | 110.905 | 3080.486 |
| `s3-p4` | 111.235 | 111.669 | 948.844 |
| `lz4-w1` | 52.358 | 66.594 | 192.580 |
| `lz4-w2` | 52.527 | 67.593 | 100.874 |
| `lz4-w4` | 51.954 | 68.013 | 55.815 |
| `lz4-w8` | 52.887 | 66.172 | 30.672 |
| `s3-w1` | 109.331 | 144.245 | 1763.248 |
| `s3-w2` | 106.901 | 134.832 | 927.741 |
| `s3-w4` | 112.236 | 142.895 | 497.969 |
| `s3-w8` | 112.407 | 136.944 | 482.469 |

[observed] Warm critical paths below use each N=1 run’s measured declaration times, with cache hits at zero. Full paths for every N are retained in metadata.

- `lz4-w1`: 15.167 s path; 191.502 s serial sum. Largest path nodes: `Lz4W.Paths.P.insert_halves` (14.878 s); `Lz4W.Paths.P.pattern_builder` (0.271 s); `Lz4W.Paths.P.pattern2_builder` (0.008 s); `Lz4W.Paths.P.small_copy_ready` (0.005 s).
- `s3-w1`: 77.216 s path; 1762.240 s serial sum. Largest path nodes: `Validator.Lower.FragmentV1Alloc.lexerLabels17_eq._proof_1_1` (76.811 s); `ConcreteCertificate.lexer_certificate` (0.382 s); `Validator.Lower.FragmentV1Alloc.lexerLabels17` (0.019 s); `Validator.S3.lexer_arm64_run` (0.002 s).

<!-- END MEASUREMENTS -->

## Exact commands

[observed] From the repository root (the driver changes cwd into PACKAGE before
running Lake, and wraps every worker in the external guard):

```sh
python3 showcase/checking/replay-cache lz4-p1-final validator-lz4w Lz4W.Headline -j 1 --cold
python3 showcase/checking/replay-cache lz4-p4 validator-lz4w Lz4W.Headline -j 4 --cold
python3 showcase/checking/replay-cache s3-p1 validator Validator.S3.Axioms -j 1 --cold
python3 showcase/checking/replay-cache s3-p4 validator Validator.S3.Axioms -j 4 --cold
for n in 1 2 4 8; do
  python3 showcase/checking/replay-cache s3-w$n validator Validator.S3.Axioms -j "$n" --invalidate raw/cc0b/s3-marginal.selection
done
for n in 1 2 4 8; do
  python3 showcase/checking/replay-cache lz4-w$n validator-lz4w Lz4W.Headline -j "$n" --invalidate showcase/checking/lz4-image.selection
done
python3 showcase/checking/cache-trust.py --tag trust-final
```

[observed] Tags must be fresh directory names. The default cache is
`raw/ck1d/cache/`; `--cache` selects another local cache. Each worker uses:

```text
python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py
  raw/ck1d/TAG/wN.log
  python3 showcase/checking/replay-cache --child raw/ck1d/TAG/wN.status.json
  lake env lean --run showcase/checking/ReplayCache.lean
  TARGET EXPORT_OR_DASH REQUEST_FIFO RESPONSE_FIFO
```

[observed] Use the Python driver as the entry point. The Lean header retains
earlier per-unit request names; its actual FIFO protocol batches them as
`["task", [[dependency unit members], ...], [checked unit members]]`, returning
`["accepted", kernelNanoseconds]`, or uses `["quit"]`. The code and its header
are preserved byte-for-byte because both are included in the measured cache's
tool identity; this paragraph is the protocol erratum. The public invocation
and four Lean CLI arguments at the top of the file are current.

[observed] The actual root CLI argv, guard log and wait4 status remain under each run
directory. Worker argv and fixed environment settings follow the pinned tool
source and the command expansion above; they are not separately captured
process-command-line probes. FIFOs are local mode 0600. The
driver and Lean source each state usage at the top and stay below 1,500 lines.

## Interpretation

[observed] LZ4 N=1 spends 118.952 s before replay in import/export plus
hash/graph/audit/lookup; S3 spends 253.576 s. The serializer exports and hashes
all imported kernel terms on every run, including unchanged fixed data.
Selection matching also scans all constants for each selection line; S3's
938-line selection adds work inside this measured phase. No separate timer
isolates selection matching or authentication cost. The phase table therefore
must not be read as attributing the entire warm/cold difference to cache lookup.

[inferred] Reusing securely bound canonical inventories and improving selection
matching could reduce this orchestration floor, but neither improvement was
implemented or assigned a measured factor here. The current tool cannot reach
60 seconds end to end through worker scaling alone while its pre-replay phase
already exceeds 60 seconds.

[observed] S3's N=1 critical path includes a 76.811 s F17 label-map auxiliary.
LZ4's conservative selection includes the otherwise reusable `insert_halves`
proof, 14.878 s on its N=1 path. The smaller 1,982-unit LZ4 marginal selection
was not substituted for the requested 4,570-unit selection.

[inferred] Even with zero orchestration overhead, the current atomic S3 path
exceeds 60 seconds. More workers cannot cross that bound without reducing or
splitting the dominant declaration. S3 N=8's near-N=4 time is a result under
the stated memory admission policy and current load, not evidence that the DAG
has no additional parallelism. These are single passes, not speedup distributions.

[observed] The side-build progress snapshots show clean, tune, s6 and s6final
transitions during this lane. Its later marker reads `19:20:22Z SIGCONT lake
57258 lean 75966 (8-worker run + 1z original replay finished)`. This is the
orchestrator's reported state; this lane never sent any signal to that build.
No pause start is present in the progress file, so its duration is not inferred.
Start/end uptime and the complete available progress text accompany every row.
The log-tail field samples `validator-clean-2.log`, not each later package log.

## Validation and handoff

[observed] All four primary populate rows and all eight warm rows passed.
`raw/ck1d/schedule-validation.json` independently recomputes serial sums and
critical paths from the raw graphs/events, confirms exact miss coverage,
checks dependencies were ready before every dispatch, and checks jobs never
overlap within one worker. `selection-validation.json` confirms exactly 4,570
LZ4 / 938 S3 selected units missed for every N, all other units were authentic
hits, fresh audits matched cold, and checking-source hashes match this delivery.

[observed] `input-oleans-comparison.json` confirms all 10,306 recorded olean
parts (3,665,632,736 bytes) are unchanged, with zero missing files. The initial
available inventory was extended with package parts including LZ4-specific
modules; all had mtime/ctime before lane start. `provenance.json` pins source,
selection and available historical-profile hashes. LZ4's optional historical
profile was absent at `raw/cc0/lz4-project.tsv`; scheduling used available S3
weights for shared work and the documented default otherwise.

[observed] An earlier LZ4 cold run (`lz4-p1`, 557.378 s) used an earlier
sampling/audit harness and is excluded from the primary table. The final-source
repeat is `lz4-p1-final`. Compilation/serialization trials, an initial minimal
environment missing implicit string-literal helpers, and a concurrent smoke's
SQLite lock failure remain raw evidence and are excluded. `CACHE-worklog.md`
preserves the in-progress report; `progress.txt` records the measurement queue.

[observed] Every primary worker command exited successfully and all measurement
processes have finished. No commit is made; the real Git index remains unchanged
because its shared worktree lock is outside the writable sandbox.


[observed] Final `npm run check` passed (exit 0, 5.69 s; Node v26.11.1,
Python 3.9.6): caps, 22/22 regression tests, issue format, 134 LLP documents,
9,511 references, zero reference errors and zero unchecked references.
The temporary index included all four deliverables; its staged whitespace
check also passed. Exact argv/environment and output are in
`raw/ck1d/check-final.json` and `check-final.log`.

```sh
GIT_INDEX_FILE="$PWD/raw/ck1d/check.index" \
GIT_OBJECT_DIRECTORY="$PWD/raw/ck1d/check-objects" \
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
npm run check
```

[observed] Handoff 2026-11-02 19:50:41 UTC, before the 20:18:18 UTC hard stop. All lane measurement workers have exited. The four new files remain unstaged in the real index for the orchestrator; no commit was made. The independent side build is left alone.
