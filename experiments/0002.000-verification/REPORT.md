# Verification cost pilot — 2026-10-23

[observed] This directory is the evidence of [LLP 0002.002](../../llp/0002.002-cheaper-formal-verification.research.md), which was numbered LLP 0002.000 when the work was done and renumbered at merge on 2026-10-23. The directory name and every file under `raw/` keep the original number so that recorded paths and hashes stay true.

[observed] This report preserves the initial numeric/lifecycle pilot. The
subsequent [complete integer-branch and real-consumer study](complete/REPORT.md)
extends its scope and records additional correspondence defects and repairs.
Its claims and costs are separate from the historical measurements below.

[confirmed] ccheever asked to run the experiments proposed from
[LLP 0002.002 §6](../../llp/0002.002-cheaper-formal-verification.research.md#6-how-to-find-out-whether-this-is-cheaper).
This authorizes isolated experiment code and measurements. It adds no production
solver integration, language feature, dependency, or CI gate.

## Result and interpretation

[observed] Both methods establish the four selected integer-codec claims under
the stated translation and solver assumptions. Complete bit-vector unrolling
had a **0.160 s median warm arm time**, versus **1.017 s** for the arithmetic
arm, over three seeds on this shared Mac. Two benign source edits needed no
proof-script changes. The final controls all detect their intended defects.
The separate lifecycle model passes finite exploration and an inductive check.

[observed] Independent review found **two material source-to-model defects**
in the first implementation: absolute cursor observations were interpreted as
payload-relative observations, and a changed length-rejection guard was ignored.
Both could produce false positive source claims. They were fixed by narrowing
the accepted proof fragment and adding source and model controls. Earlier
results remain available; they are not the final evidence.

[inferred] This supports trying complete unrolling for small fixed-width
numeric kernels. It does **not** establish a corresponding reduction in total
verification cost. Source correspondence and review required more engineering
than the subsecond solver calls. No human-hour, agent-token, dollar-cost, or
production-reuse break-even comparison was measured. No language addition is
justified by this pilot alone.

## Exact scope and trust

[observed] [The bridge](bridge/BRIDGE.md) uses Laser's real parser and semantic
types to extract the integer branches of
[codec.lsr](../../examples/key_encoder/codec.lsr). It checks the surrounding
dispatch shape and selected statement order. The proof consumer validates its
supported fragment before constructing obligations. Final runs hash the source,
experiment code, local Rust dependencies, prelude, and Pilot executable before
and after the run: all 168 recorded inputs were unchanged.

| Goal | Domain and observation |
|---|---|
| G01 | Every `i64` and all eight positions: exact tag/sign-biased big-endian bytes, with checked conversions and intermediate operations |
| G02 | Every eight-byte payload: every decoder prefix, multiplication before addition, and conversion remains within its actual numeric type |
| G03 | One integer's source-derived encoding decodes to that integer; the selected successful-input length guard is fixed and checked |
| G04 | For every pair of `i64` values, signed order holds iff the exact encoded bytes compare lexicographically in that order |

[observed] The arithmetic arm uses Z3 integers with explicit base-256 lemmas.
The other arm completely expands the eight encoder and seven decoder iterations
into bit-vector formulas, including widened overflow checks. Both consume the
same extracted terms and use Z3 package **4.15.3.0**, library **4.15.3**. The
package and library versions are enforced. The differing primitive translations
remain trusted: see [PROOFS.md](PROOFS.md). Z3's
[bit-vector documentation](https://microsoft.github.io/z3guide/docs/theories/Bitvectors/)
and [arithmetic documentation](https://microsoft.github.io/z3guide/docs/theories/Arithmetic/)
describe the underlying theories.

[observed] These are **solver-trusted conditional proofs**, with no Lean kernel
check or independently replayed proof certificate. AST extraction, type
correspondence, primitive interpretation, and Z3 remain in the trust boundary.
The saved compressed SMT2 queries are reproducibility inputs, not certificates.
Source hashes detect stale source; they do not prove translation correctness.

[observed] Allocation is assumed successful and accesses are conditional on
the selected valid payload/cursor context. No general buffer frame, cursor
safety, truncated-input theorem, string codec, arbitrary list traversal,
compiled artifact, or whole-runtime correctness claim is made. G01–G04 are
one dependent claim package, not four independent workload successes.

## Codec measurement and maintenance

[observed] The primary evidence is [raw/final-checked/summary.json](raw/final-checked/summary.json).
Original-source seeds are 17, 29, and 43. Trial order is shuffled with seed 91;
arm order alternates, three trials each way. Each query has a 5 s timeout.
All original and benign-edit goals complete; there are no solver unknowns.
Maximum means the largest of three observations, not an estimated tail quantile.

| Measure | Arithmetic | Complete bit-vector unroll |
|---|---:|---:|
| Original, median arm wall time | 1.017 s | 0.160 s |
| Original, maximum arm wall time | 1.246 s | 0.163 s |
| Rename `shift` to `shift_bits` | 1.082 s | 0.131 s |
| Reassociate `(7-i)*8` to `56-i*8` | 0.565 s | 0.118 s |
| Original queries, including lemmas/reuse | 34 | 22 |
| Proof-script changes for the two edits | 0 | 0 |

[observed] These arm times include formula construction, solving and query
capture, but exclude shared extraction, interpreter startup and source authoring.
The full final matrix, including extraction and Pilot controls, took **8.179 s**.
Peak proof-process RSS across final trials was **63,963,136 bytes**. RSS is
process-wide for both arms, not an arm attribution. Query artifacts for a
successful paired run are about 15 KB compressed; no certificate was emitted.

[observed] Shared cold setup was **5.602 s** to create the isolated Python
environment and install Z3, plus **5.311 s** for a fresh standalone Rust bridge
build. Five earlier warm extraction samples had a **0.092 s median** and
**0.118 s maximum**, including Python and type checking. These costs belong to
both routes and must not be treated as free. Logs are in
[environment.json](raw/environment.json) and
[bridge measurements](raw/bridge/measurements.json). Build caches remain outside
tracked evidence. The bridge author recorded approximately seven minutes of
concurrent agent authoring before review; this is not a human-effort estimate.
Full authoring/review CPU and agent use were not instrumented, so a total-cost
winner cannot be calculated.

[observed] The held-out helper is a hand-modeled synthetic minimum-by-encoded-key
operation. It consumes G04 as a call-level law only after that law succeeds for
the current source. Its query succeeds without replaying the encoder body.
This demonstrates reuse mechanics; it is not a source-extracted helper or an
identified production consumer and supplies no amortization count.

## Controls and review repairs

[observed] Final source/model controls and their actual outcomes:

| Change | Outcome |
|---|---|
| Reverse byte order with shift `i*8` | G01 counterexample in both arms; dependent G03/G04 withheld; existing Pilot fixtures fail |
| Retain an old IR after changing source | Hash mismatch, `binding-rejected`, no proof arms run |
| Use truncating-shift behavior for the model of `-1` | Independent Pilot comparison fails with exact differing bytes |
| Insert an additional output effect | Source extraction rejects |
| Replace high-byte or loop read with `input[0]` | Source extraction rejects; actual Laser fixtures fail |
| Branch on the absolute decoder cursor | Source extraction rejects; actual Laser fixtures fail |
| Change the remaining-length guard from `<8` to `<9` | Proof-fragment validation rejects; actual Laser fixtures fail |

[observed] The positive Pilot comparison checks **81 integer values and 35
arbitrary payload samples** for each of the original and two benign variants.
These samples exercise correspondence and are not the all-input proof. The
negative model check specifically finds `[2,127,255,…]` versus `[2,128,255,…]`
for `-1`. Source mutations also run the existing codec fixtures independently.
Nine bridge tests and twelve proof-consumer controls pass after the repair.

[observed] The independent Codex review is preserved in
[codex.md](raw/review/codex.md), against the frozen
[packet](raw/review/packet.md) and [input manifest](raw/review/input.json).
The two review findings were substantive: the first implementation proved all
four goals after changes that make the actual decoder read its tag byte or
return `None`. Fragment rejection is the repair; the experiment has not acquired
a proof of arbitrary source translation. The [Codex final follow-up](raw/review/codex-final.md)
verifies the repairs and current input hashes and returns READY.

[observed] The mutually blind [Grok review](raw/review/grok-final.md) returns
READY on the original frozen packet's numeric and lifecycle reasoning. It did
not reproduce solver results or verify later fixes, and it missed the bridge
defects reproduced by Codex. This is not unanimous validation of the original
source correspondence. Both received reviews and their differing scope are
preserved. Grok's first headless phase ended after tool use without a verdict;
a resumed, tool-disabled phase produced the actual final review. Together those
phases report 605,313 tokens including cached input, and 1,183 s elapsed. These
are partial review costs; total program agent use remains unavailable.

[observed] Development history is retained. `proofs-development-1.json`
records an orchestration error; development 2 used a subsequently corrected
`i53` range and is not final evidence. `raw/codec/` initially happened to put the
arithmetic arm first in every trial; `raw/codec-final/` counterbalanced order
but predates review fixes. Those two summaries also misclassified the correctly
rejected stale model because the harness initially looked at process exit
instead of the explicit `binding-rejected` result. `raw/codec-reviewed/` checks
the proof-consumer repair; `raw/final/` follows both bridge and consumer repairs. `raw/final-handoff/` additionally fixes the runner freshness issue below.
The primary **`raw/final-checked/`** repeats the complete matrix after correcting
a lifecycle source-reference comment and verifies unchanged inputs. No old result was silently replaced.

[observed] Follow-up review found a third issue in the runner: it ignored
failed proof-process exits and could reuse an old JSON report. The final runner
requires a new or empty output directory, successful subprocess exit, and a
fresh report before classifying any goal or report-based control. An actual run
under Python without Z3 exits 1 with positive-goal and wrong-order success flags
false; an attempt to reuse the populated output directory exits 2 before work.
[Freshness controls](raw/runner-freshness-controls.json) preserve both outcomes.
The earlier recorded successful runs had exit 0; this finding did not invalidate
their measurements, but would have made later reruns unreliable.

## Lifecycle experiment

[observed] [LIFECYCLE.md](LIFECYCLE.md) and
[lifecycle-results.json](lifecycle-results.json) define the separate seven-event
model, source correspondence table, and host assumptions. It combines one watch
registration with one host-operation slot. Finite exploration completes the
reachable graphs at generation/sequence caps 1 through 4: **99, 264, 550, 990
states**, respectively; the largest has **20,100 transitions**. Four defects
(stale generation, stale sequence, premature retirement, detach releasing host
state) are each detected within two events.

[observed] The target properties alone were not inductive: three symbolic
counterexamples exposed missing supporting invariants, not reachable baseline
failures. Adding eight supporting groups gives eleven invariant conjuncts.
All **89 base, preservation and publication obligations** are unsatisfiable when
negated, with zero unknowns. The strengthened induction took **0.049 s**; the
complete recorded lifecycle run took **0.616 s**. This establishes safety for
arbitrary trace lengths of this model, using unbounded mathematical counters.
It does not prove unbounded numbers of registrations/operations, eventual host
completion, or the checked-`i53` runtime implementation. The finite and symbolic
engines share transition definitions, so they are not independent models.

## Conditional follow-ups and decision

[inferred] Keep the production codec unchanged. The proposed pure-kernel/wrapper
comparison was conditional on measured wrapper-state proof cost; G05–G08 were
outside this pilot, so that condition was not established. The review failures
make source correspondence a demonstrated concern, but do not quantify a
runtime-preserving refactor's benefit. A future wrapper trial must cover early
returns, partial output and allocation outcomes, not just retest G01–G04.

[observed] The existing masked-cast range-analysis regression passes
([log](raw/existing-range-analysis.log)). [Inferred] Exporting those facts was
also conditional: numeric bounds/casts are already cheap in these runs, and
the largest arithmetic cost is the ordering query. No range-export bridge or
new analysis was implemented. Neither conditional follow-up is presented as
a completed cost comparison.

[inferred] The next implementation candidate is a narrow, independently tested
source bridge plus complete unrolling for fixed numeric helpers. Strengthen its
mutation controls and correspondence checks before enlarging the accepted
fragment. Keep reusable arithmetic laws available, but require real consumers
before building a theorem-library or proof-cache service. For lifecycle work,
the useful next step is an explicit runtime-to-model relation. These findings
do not call for new Laser syntax yet.

## Reproduction and repository verification

[observed] Run from the repository root, with Rust and Python 3 available. Choose fresh
output paths for each rerun:

```sh
python3 -m venv /tmp/laser-verification-venv
/tmp/laser-verification-venv/bin/pip install -r experiments/0002.000-verification/requirements.txt
cargo build --workspace
/tmp/laser-verification-venv/bin/python experiments/0002.000-verification/run.py --output /tmp/laser-codec-recheck
/tmp/laser-verification-venv/bin/python experiments/0002.000-verification/lifecycle.py --output /tmp/laser-lifecycle-recheck.json
```

[observed] Full workspace tests passed in **4.681 s**. The existing codec tests
passed 4/4; lifecycle tests passed 12/12 and subscription tests passed 15/15.
`npm run check` passed in **5.33 s**, including all 22 caps regressions and
347 references with zero errors or unchecked targets
([gate log](raw/repository-check-final.log)). An initially broken lifecycle
reference was repaired to the actual LLP heading and the experiments rerun.
The source branch and unrelated preexisting worktree changes were preserved.
