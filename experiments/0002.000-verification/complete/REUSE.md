# Real consumer reuse and cost study

[observed] Read-only inventory of Laser's examples found no application caller
of `examples/key_encoder/codec.lsr`. `log_explorer` filters parsed text;
`subscription` uses URL paths; `regatta` computes race scores. Claiming a second
synthetic integer helper as application reuse would overstate the evidence.

[observed] A real first-party consumer exists in the local Snapback 4 source:
`/Users/ccheever/projects/snapback-sb4/snapback4/crates/snapback4-core/src/rows.rs:39`,
`scan_range(prefix, bounds, dir)`. It calls the ordered key encoder to construct
lower and upper byte bounds, applying `gte` with `lo.max(with(value))` and `lt`
with `hi.min(with(value))`. The function returns no interval when `lo >= hi`.
The SQLite store (`src/store.rs:531`), Postgres store
(`src/engine/postgres/store.rs:277`), in-memory store (`src/rows.rs:323`), and
device store call it. Their byte scans use inclusive lower and exclusive upper
bounds. This is application storage logic with an existing ordered-integer
need, rather than a helper invented for this experiment.

[observed] The local Snapback checkout's HEAD at inventory was
`187d98b1f417d30db9693a74192e89fbe671ca15`. Working-file hashes (the actual
read inputs, which may differ from HEAD) were:

| Path relative to Snapback root | SHA256 |
|---|---|
| `snapback4/crates/snapback4-core/src/rows.rs` | `c2e842bd8930fbcf6e74456ee0358fc6634b24d06fc93d8463b2e7d56f2d8c2a` |
| `snapback4/crates/snapback4-core/src/key.rs` | `f0c158291d2c38f20e9efda5bcb919f946be18b8c180f5cddc43375e18915c8c` |
| `snapback4/crates/snapback4-core/src/store.rs` | `78f3ad935aad0bb4b2e6b388f6924ceb176833539f250b9037c2f1d3653ef6d4` |
| `snapback4/crates/snapback4-core/src/engine/postgres/store.rs` | `7376ff8f68c8d69b311ecefdbb8dfcf6634e8cf25c894b9a635603273f94b65d` |

[observed] The chat application's `snapback/schema.q:60` has the index
`byConvTime: conversationId, at, id`, and its `thread` query at line 75 paginates
that index. This corroborates the product's integer timestamp/index/cursor need;
it does not demonstrate a deployed Laser caller or exercise every range-bound
combination. The consumer source and its actual store callers are the primary
reuse provenance.

[observed] The implemented port is
[scan.lsr](reuse/consumer/scan.lsr), restricted to the existing scanner's integer
`gte`/`lt` case. It takes an arbitrary **encoded byte prefix**, computes
`lo=max(prefix,prefix++Int(low))` and
`hi=min(prefix++[255],prefix++Int(high))`, and returns no interval when `lo>=hi`.
The membership caller appends an integer and an arbitrary byte suffix, matching
the role of an index's ID tie-breaker. Other `gt`/`lte`, word, cursor, and direction
branches of Snapback's API are outside this selected case.

[observed] The [frozen original scanner](reuse/upstream_scan_range.rs) and
[original key module](reuse/upstream_key.rs) are actual source snapshots, with
[provenance](reuse/provenance.json). The [compile adapter](reuse/upstream_fixture.rs)
provides a scalar value enum and bounds declarations. Its reached integer,
string-prefix, ID-suffix, and scanner implementations are the original code.
The unused non-scalar JSON fallback explicitly panics; its value variants are
absent from the adapter, so it cannot be reached. This is a standalone compile
adapter, not a build or verification of the whole Snapback repository.

[observed] The adapter produces 108 [recorded fixtures](reuse/fixtures.jsonl):
three prefixes, three suffixes, and twelve interval/value cases, including
signed extrema, empty/reversed intervals, zero crossings, and byte boundaries.
The Laser fixtures assert both exact bounds and membership. Snapback uses
integer tag 4; the adapter changes the newly appended integer's tag to Laser's
2 when reporting expected bounds, leaving the opaque prefix bytes unchanged.
This is an explicitly changed wire format in an application port. It is not
Snapback wire compatibility or a production deployment.

[observed] The [reuse bridge](reuse/bridge/src/main.rs) uses Laser's actual parser
and typechecker. It emits the entire supported consumer statement tree, inferred
expression types, and resolved constructor/function/method identities. It
rejects extra declarations and unsupported statement/expression forms. The
[proof interpreter](reuse/prove.py) further rejects forms outside its modeled
sequence operations. It validates consumer source and IR hashes, the exact
codec source/IR, required library goals and each referenced query, pinned solver
identity, library query artifact SHA256, and the current source/tool dependency
hashes. A matching source filename or top-level `proved` label is insufficient.

[observed] Both routes prove the same two statements for all signed i64
`low`, `high`, `x` and arbitrary finite byte prefix/suffix with
`prefix.len+9+suffix.len <= usize64_max`, conditional on completed host execution:

- The returned byte interval exists iff `low < high`.
- The source-constructed key is in that interval iff `low <= x < high`.

[observed] Both use the same G01 exact-encoding and G06 prefix/append facts.
The direct route expands the current complete source encoder into its caller's
three numeric-order comparisons. The reuse route additionally requires the
current source's checked G04 law, then uses call-level comparison Booleans. Its
caller query contains no encoder body terms. The library source hash and every
library proof/semantic/bridge/compiler dependency must still match; source
renaming also requires fresh library extraction and proving.

[observed] Shared structural obligations define full byte-list lexicographic
order by an existential first differing index, universal equality at earlier
indices, and the shorter-list rule. Over arbitrary byte-array prefix/suffix and
unbounded mathematical lengths, Z3 checks that
`(prefix++A9++suffix) < (prefix++B9)` iff the nine-byte atoms compare in that
order. It also checks prefix/upper-bound ordering. The suffix loop is summarized
by checked invariant entry, preservation, exact exit, capacity, and decreasing
remaining-length obligations; no sampled maximum length replaces induction.
The source-to-VC translation and the ordinary loop-invariant inference rule are
trusted, as are primitive list clone/push/iteration and the stated lexicographic
comparison semantics. These are solver-trusted proofs, without an independent
kernel certificate or a proof of Rust/Pilot correspondence.

[observed] Prospective timing began at `2026-10-23T21:46:03Z`; the first
implementation freeze was `2026-10-23T21:56:33Z`, an elapsed 10m30s. That interval
includes code/model authoring, fixture work, failed attempts, and initial runs;
it is not a human-hours or CPU estimate. Earlier inventory start time, per-route
model calls/tokens, and human hours were not instrumented. An earlier chat
estimate of the start time was corrected and is not a timing observation.
[Development failures and repairs](reuse/development.json) include a discarded
zero-fixture scratch test; the runner now requires exactly 108 fixtures and
rejects missing outputs. No vacuous fixture result contributes to the evidence.

[observed] The [runner](reuse/run.py) measures command wall and child CPU time,
PIDs, logs, and cumulative child RSS highwater. Its fresh build uses a new target
directory; Python processes restart for every proof. “Warm” describes retained
build artifacts and a shared machine, not a persistent solver or a hardware-cold
filesystem measurement. The matrix includes native fixture regeneration,
typechecking, Pilot fixtures, typed consumer extraction, fresh complete library
extraction/proof, direct/reuse caller checks, three legitimate consumer edits
(rename, independent-bound reordering, reversed empty-interval conditional), two library edits
(rename and arithmetic reassociation), bad-source and stale-evidence controls.
Both routes retain identical claims, source, domain, successful-host premise,
and shared setup. No new dependency or blocking CI gate is introduced.

[observed] Independent review exposed material consumer-translation defects in
shadowing and nested return handling; self-audit also found empty-suffix and
short-circuit defects. The pre-review `raw/final` result and first repair
`raw/final-reviewed` run are superseded. The second reviewed matrix is also
superseded after independent review exposed overlapping `Some` dispatch.
Repairs and retained probes are in
[round 1](reuse/raw/review-repair-1/REPAIRS.md),
[round 2](reuse/raw/review-repair-2/REPAIRS.md), and
[round 3](reuse/raw/review-repair-3/REPAIRS.md). The final admitted consumer
fragment rejects every explicit return, duplicate/shadow binder, direct-name
let alias, and arbitrary composite collection initializer. Option dispatch
additionally
requires exactly one unguarded `Some` arm with a two-binding tuple and one
unit `None` arm; duplicates and other selectors reject. Valid early return
is now an unsupported benign control; the positive maintenance variant reverses
the final conditional. Successful report labels from older revisions do not
override these review findings.

[observed] The first full matrix is retained in
[development-1](reuse/raw/development-1/summary.json). It proved the positive
consumer cases, but is **invalid as final evidence** because the input manifest
detected changes to `prove.py` and `run.py` during the run. It also initially
misclassified two unsupported edits as expected Pilot defects, although their
observed interval-membership behavior was unchanged. Final accounting separates
semantic defects from supported-fragment rejection; passing samples are not
presented as defect detection.

[observed] The definitive [reviewed matrix](reuse/raw/final-reviewed-3/summary.json)
succeeds with **96 recorded commands, 178 unchanged input hashes, eight paired
trials (sixteen caller proof invocations), and all seventeen source/evidence
controls**. Its wall time was **65.334 s**; summed command child CPU was
**67.598 s**, a different measure on this shared machine. Baseline seeds were
17, 29, 43; route order alternates. The exact
[code freeze](reuse/raw/review-repair-3/freeze.json) remains current. No unknown
is counted as a proof.

| Observable cost on final reviewed code | Direct expansion | Order-law reuse |
|---|---:|---:|
| Baseline median caller query solving | 0.4517 s | 0.0072 s |
| Baseline median full fresh-process proof (startup, validation, structural lemmas, construction, solving, artifacts) | 0.7189 s | 0.1753 s |
| Baseline median typecheck + 108 Pilot fixtures + typed extraction + full proof process | 0.9809 s | 0.4432 s |
| Rename caller variables: shared checks/extraction + proof | 1.0452 s | 0.4326 s |
| Reorder independent bound computations: shared checks/extraction + proof | 1.2618 s | 0.5039 s |
| Reverse empty-interval conditional: shared checks/extraction + proof | 1.0784 s | 0.5098 s |
| Proof/interpreter repairs for those three admitted source edits | 0 | 0 |

[observed] [Route validation](reuse/raw/final-reviewed-3/route-validation.json)
checks identical source, IR, statement, and assumptions for every positive pair.
Direct callers build three source encoder bundles and contain 70 arithmetic
shift occurrences across their saved caller queries. Reuse callers build zero
encoder bundles and contain zero such body terms; their call-level laws are
admitted only after validating the current checked G04 library evidence.

[observed] Final shared setup was **5.043 s** for a new-target consumer AST bridge
build, 0.0406 s for its warm rebuild, 0.2016 s for the original-application compile
adapter, and 0.1366 s to regenerate/validate its fixtures. The existing complete
codec bridge's warm build was 0.0766 s; its original cold build and Python/Z3
setup are recorded in the earlier experiment, not silently counted as zero.
The final baseline complete G01–G07 library proof process cost **14.371 s**,
plus 0.5352 s extraction. The renamed and reassociated codec required fresh
library proof processes of **13.571 s** and **13.693 s**, plus extraction. Cached
library results were used only for unchanged codec/tool digests. Those library
rebuilds and shared checks belong to the full observed pipeline even though the
caller itself is small.

[observed] The single G04 solver query cost 0.0087–0.0125 s across those three
fresh library versions. That marginal search time excludes inventing/reviewing
the law, the bridge, model and structural lemmas, package validation, all other
library requirements, and engineering repairs. Dividing this small number by a
caller-query saving would not yield a legitimate production break-even count.
The full library report's internal construction/output work is material:
baseline 13.456 s internal wall versus 5.091 s summed query solving.

[observed] Wrong upper-value, reversed lower-max, added empty-suffix condition,
and false short-circuit write produce actual counterexamples in both routes and
fail Pilot fixtures. Shadowing, the nested-return defect, duplicate `Some`,
and duplicate `None`
fail Pilot and reject source extraction. The duplicate-selector model controls
also independently reject at the proof interpreter. Valid early-return, fresh
composite collection
construction, and two further behavior-preserving unsupported edits are refused
by the proof fragment while Pilot fixtures pass. Stale consumer AST, changed
codec with old library, stale library-tool manifest, missing required G04 query,
and mismatched library query artifact reject before a successful consumer claim.
The outputs, query inputs, source variants, commands, process IDs, CPU and
highwater-RSS observations remain beside the summary. Query inputs are replay
artifacts, not certificates.

[observed] Review and repair are real costs. The pre-review automated matrix
cost 57.974 s; the superseded first-repair matrix cost 78.071 s; the superseded
second reviewed matrix cost 94.582 s; the initial script-development matrix cost 61.011 s and correctly detected script drift.
They remain linked as rejected development evidence rather than disappearing
from the accounting. The first implementation took a prospectively observed
10m30s to its first freeze; recorded repair intervals include 1m42s for round 1,
47s for round 2, and 73s for round 3, plus intervening audit/review and complete
reruns. These are elapsed intervals, not additive human labor or per-route billing. Independent
review provenance and overall review/model usage belong to the root audit.
Per-route model tokens, human hours, and uninstrumented initial work remain
unavailable, so the study reports full observable command pipelines and explicit
missing costs rather than claiming a total engineering-cost winner.

[inferred] One port of one existing application function is one real consumer,
not eight consumers because the matrix contains edits and seeds. Observable
pipeline latency can be compared on this case. Missing labor/model accounting
prevents a total engineering-cost winner, a monetary saving, or a production
break-even claim. The original proof/bridge setup, additional adapter and
structural lemma work, review, failed attempts, and repairs remain costs even
when a caller's solver query becomes small.

## Clean publication checkout

[observed] Before publication, the source was reapplied to clean base commit
`9c2e7fd16ec3ff7315d693bdd8b3cb439cb095ba`, excluding unrelated shared-workspace
edits. The [publication matrix](reuse/raw/publication/summary.json) succeeds
with eight positive pairs, 108 original-source fixtures per trial, seventeen
controls and unchanged input hashes. This is the checkout-bound delivery
evidence; earlier working-tree runs and their costs remain historical.

[observed] The clean matrix took 103.388 s. Baseline median full caller proof
process time was 1.3526 s direct and 0.2705 s reuse; including shared typechecking,
Pilot fixtures and extraction, the medians were 2.1178 s and 0.7706 s.
The difference is measured pipeline latency on this shared host, not total
engineering cost. This publication rerun, its fresh builds and review work
are additional recorded costs, not removed from the experiment accounting.
