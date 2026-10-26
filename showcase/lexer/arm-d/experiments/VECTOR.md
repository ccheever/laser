# Vector classification: the C ceiling reaches parity; the IR form does not

**Status:** Unverified measurements and prospective proof pricing; no proofs
**Author:** Codex, lane sc-s4vec, session 1
**Date:** 2026-10-26 UTC

[inferred] A vector-first lexer can plausibly reach arm (c) in optimized C.
This experiment does **not** establish that the verified pipeline can reach
it, or that vectors are the best route: the same C walker without masks is
already faster than arm (c), and the best mask-based IR candidate loses to
`all-postopt`. Allocate **zero proof hours to accepting these vector candidates
now**. A prospective canonical proof costs roughly **22–56 additional
lane-hours from proved s4homes for combined**, or **42–101 for the measured
postopt form**, with substantial overlap with scalar infrastructure and at
least factor-two uncertainty. These are prices, not proof attempts or budgets.

## Boundary and construction

[observed] Governing context: [SEARCH.md](../../../SEARCH.md),
[SHAPE.md](SHAPE.md), [LOWERING.md](../../../LOWERING.md), and
[LLP 0002.003 §§11.3–11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#113-s1-the-crux).
The frozen S2 IR, S3 theorem/audit, compiler, and deployed images are unchanged.
All new source is in this directory; generated source, assembly, objects,
binaries, receipts identifying comparisons, and logs are under ignored `raw/`.
No held-out input, proof attempt, commit, index operation, remote command,
or subagent was used. An equality receipt here authenticates a measurement
binding, never a theorem.

[observed] [vector.py](vector.py) constructs six S1 rows using the exact
84-word primitive, independently checked by [check_splice.py](check_splice.py).
`all` still inlines its identifier wrapper, whose scalar loop is replaced by
a call to a separately compiled primitive adapter; replacing only the old
standalone ident_end would miss almost all hot sites. `all-no-inline` keeps
its calls. Both use both scalar pipelines. `real-s1` uses
all-no-inline + postopt: the step writes the real token slot with real line
and column, and the later emit call commits the count without duplicate record
stores. Its flag is private and reset at entry; vendor lookahead and refusal
use the dummy path. It retains ordinary call/bookkeeping overhead. The
s4homes splice starts from the **proved image's exact words**, checked equal
to the current `image/s4homes` export, rather than the nozero-wide prototype.
Every adapter remains unverified; each preserves v8–v15 and x6/x30.

[observed] [vector_ceiling.c](vector_ceiling.c) uses NEON intrinsics at clang
`-O3 -mcpu=native`, then a scalar walker with the frozen algorithm's state,
indentation snapshots, refusal recovery, and output stores. It reuses arm (c)'s
generated numeric, template, vendor, trimming, declaration and punctuation
helpers. Each 16-byte block produces five u64 nibble masks: identifier
continuation (including hyphen-before-letter), digit, space/tab,
quote-or-backslash, and newline. Four bits per byte make ctz/4 the first match.
The bulk row classifies the whole input on **every timed call**. It writes
3,627,720 mask bytes for the timed input; maximum capacity is 41,943,080 bytes.
The 4/16/64 rows instead cache 64/256/1024 input bytes, rebuilding on demand;
their C context sizes are 224/704/2624 bytes. The byte-scanning C control uses
the same walker and cold helpers, with no classification stage.

[observed] [VectorWalk.lean](VectorWalk.lean) and [vector_ir.py](vector_ir.py)
construct a separate, table-free IR program. Its scanner walks masks using
scalar shifts, ctz and bounds; it replaces identifier runs, digit runs,
ordinary quoted contents, main-loop whitespace and root newline scans.
Indentation/tab accounting and cold helpers stay scalar. The ordinary and
inlined forms both run through the existing compiler, then combined or postopt.
A **93-instruction hand NEON stage** replaces an explicitly marked zero-return
placeholder; the existing compiler does not lower this stage or prove its
substitution. It builds a bounded mask cache and returns five scalar masks.
The largest ordinary/inlined forms use 23,584/23,856 private bytes, within the
canonical 25,904. They use only the frozen `$threshold` pool and keep SP fixed.

[observed] The new primitive exposed a prototype-pass defect: combined's call
filter removed saves using callee clobbers, while its dead pass still treated
BL as clobber-all, deleting a live mode load. Untimed dev comparisons caught
it. For these IR forms only, combined retains the compiler's full call protocol
in functions directly calling the primitive; all other combined passes remain.
Postopt already retains that protocol. No shared pass or proved compiler was
edited. An initial vector-SUB implementation was replaced before final timing
by existing unsigned comparison forms. All 6,940 words of ordinary combined
and 7,315 of inlined postopt decode in the pinned ISA model; no ISA extension
is needed for these hand words. This decoder check is not simulation proof.

## Two final interleaved sessions

[observed] **Unofficial Studio B**, shared Apple M5 Ultra, macOS Arm64.
Only 310 dev files, 32 committed goldens and `dev-accepted.cat` were lexed.
Every timed binary passed dev, concatenation and golden span equality before
timing; all experimental harnesses also pass the 32 expected projections.
The bulk Rust arm uses arm (b)'s existing feature and compares to those same
golden spans. All counts and executable bindings are checked by
[vector_summary.py](vector_summary.py).

[observed] Unchanged `bench/run.mjs`, nine rotating rounds/session, 50 timed
samples/process, five warmups, batch 1, explicit `--unofficial`; session two
reverses the list. Each cell is the median of nine process medians, with their
min–max. Ratios use that session's default arm (b). **576/576 final rows**
consume 1,451,061 bytes, emit 259,741 tokens, and have zero refusals. Input
SHA-256 is `eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Rust 1.99.1, clang 21.0.0, Lean 4.34.1, Node 26.11.1, Python 3.9.6;
Rust builds use `-C target-cpu=native`. Raw files are
`vector-timing-{1,2}.jsonl`, matching logs, `vector-results.json`, and equality
receipts `shape-vector-*-equal.json`. Loaded image/executable hashes and load
averages are retained per row. Two earlier 31-arm sessions are retained as
`vector-exploratory-timing-*`; they are superseded by the complete pair that
also includes arm (b)'s bulk feature.

| Row | Session 1 ms [range] | /b | Session 2 ms [range] | /b |
|---|---:|---:|---:|---:|
| arm-b | 1.510 [1.498–1.860] | 1.000× | 1.644 [1.493–1.733] | 1.000× |
| arm-c | 2.935 [2.881–3.473] | 1.944× | 2.988 [2.900–3.095] | 1.817× |
| arm-d-proved | 32.402 [32.066–34.999] | 21.462× | 33.612 [32.800–36.409] | 20.445× |
| s4homes | 24.987 [24.567–26.306] | 16.551× | 25.523 [24.768–28.723] | 15.525× |
| all-combined | 6.716 [6.575–7.147] | 4.449× | 6.866 [6.651–7.102] | 4.176× |
| all-postopt | 5.222 [5.168–5.571] | 3.459× | 5.470 [5.245–5.772] | 3.327× |
| all-no-inline-combined | 7.607 [7.534–7.833] | 5.039× | 7.761 [7.580–8.427] | 4.721× |
| all-no-inline-postopt | 6.378 [6.350–7.511] | 4.224× | 6.538 [6.338–6.709] | 3.977× |
| all-combined-s1 | 6.654 [6.614–6.920] | 4.407× | 6.768 [6.580–7.114] | 4.117× |
| all-postopt-s1 | 5.491 [5.436–5.639] | 3.637× | 5.639 [5.466–5.899] | 3.430× |
| all-no-inline-combined-s1 | 7.706 [7.645–8.022] | 5.104× | 7.839 [7.706–8.334] | 4.768× |
| all-no-inline-postopt-s1 | 6.305 [6.241–6.550] | 4.176× | 6.400 [6.259–7.203] | 3.893× |
| real-s1 | 6.305 [6.218–6.402] | 4.176× | 6.409 [6.254–7.777] | 3.898× |
| s4homes-s1 | 20.879 [20.630–21.316] | 13.830× | 21.322 [20.712–21.841] | 12.969× |
| ceiling | 2.663 [2.509–3.058] | 1.764× | 2.819 [2.567–3.194] | 1.715× |
| ceiling-4 | 3.226 [3.125–3.595] | 2.137× | 3.420 [3.143–3.842] | 2.080× |
| ceiling-16 | 3.031 [2.927–3.292] | 2.008× | 3.225 [2.970–3.424] | 1.962× |
| ceiling-64 | 3.024 [2.960–3.336] | 2.003× | 3.219 [2.996–3.645] | 1.958× |
| c-scalar | 2.714 [2.656–2.828] | 1.798× | 2.847 [2.705–3.110] | 1.732× |
| b-bulk | 1.956 [1.922–2.153] | 1.296× | 2.135 [1.998–2.254] | 1.299× |
| ir-combined-4 | 9.428 [9.352–9.878] | 6.245× | 9.645 [9.541–9.841] | 5.867× |
| ir-combined-16 | 9.338 [9.255–9.638] | 6.185× | 9.636 [9.427–9.979] | 5.861× |
| ir-combined-64 | 9.337 [9.230–9.918] | 6.185× | 9.487 [9.291–10.115] | 5.771× |
| ir-postopt-4 | 7.717 [7.650–9.154] | 5.112× | 7.941 [7.664–8.243] | 4.830× |
| ir-postopt-16 | 7.588 [7.499–7.971] | 5.027× | 7.823 [7.548–8.210] | 4.758× |
| ir-postopt-64 | 7.576 [7.538–8.473] | 5.018× | 7.840 [7.640–8.409] | 4.769× |
| ir-inline-combined-4 | 9.062 [8.936–10.009] | 6.003× | 9.257 [8.929–9.442] | 5.631× |
| ir-inline-combined-16 | 8.923 [8.838–10.495] | 5.910× | 9.133 [8.901–9.314] | 5.555× |
| ir-inline-combined-64 | 8.880 [8.767–9.879] | 5.882× | 9.028 [8.814–9.320] | 5.492× |
| ir-inline-postopt-4 | 6.614 [6.579–8.059] | 4.381× | 6.868 [6.684–7.001] | 4.177× |
| ir-inline-postopt-16 | 6.533 [6.372–7.494] | 4.327× | 6.646 [6.453–6.707] | 4.042× |
| ir-inline-postopt-64 | 6.462 [6.388–7.362] | 4.281× | 6.616 [6.458–6.708] | 4.024× |

[observed] In the table, `real-s1` is the all-no-inline/postopt fusion;
`ceiling` is whole-input C masks; suffixes 4/16/64 are cache block counts;
`c-scalar` is the byte-scanning C walker; `b-bulk` is default arm (b) plus
`block-masks`. Unqualified all rows are scalar controls. All candidates have
no theorem or receipt; only the two named proved controls have proved images.

[observed] The C bulk ceiling is **2.663 / 2.819 ms**, **0.907× / 0.943× arm (c)**.
The same byte-scanning walker is **2.714 / 2.847 ms**; masks save only
**1.9% / 1.0%**. The best bounded C cache (64 blocks) is
**3.024 / 3.219 ms**, **1.030× / 1.077× arm (c)**. The best IR form,
inlined postopt with 64 blocks, is **6.462 / 6.616 ms**,
**2.20× / 2.21× arm (c)** and **23.8% / 21.0% slower than all-postopt**.
Its combined counterpart is **8.880 / 9.028 ms**.

[observed] S1 improves s4homes by **16.4% / 16.5%**. On all-combined
its apparent gain is only **0.9% / 1.4%**; on all-postopt it is
**5.2% / 3.1% slower**. No-inline postopt saves **1.1% / 2.1%**;
writing the real output buys **0.0% / -0.1%** beyond that dummy splice.
Rust bulk masks cost **29.6% / 29.9% more time** than default b.

[inferred] The small C/S1 differences are not credible wins beyond noise:
default b itself shifts from 1.510 to 1.644 ms between sessions, and
within-session ranges overlap. The C ceiling establishes possibility
with clang, not a vector-specific advantage or a fast verified-pipeline
candidate. Bounded classification plus existing scalar lowering does
not reach the registered minimum. There is no measured reason to pay
the additional vector proof cost before improving the walker/lowering.

## Exact prospective refinement obligation

[inferred] Keep the headline literally **`Refines lexerS3 vectorImage.toArtifact`**,
with the current Refines definition and **no new assumptions or pools**.
The chosen future image would contain the hand stage and compiler-produced
walker, not clang's words. `ProgramContract lexerS3` is reused; prove
Compatible and universal Coverage for that artifact. For every `a, m, initial`
satisfying the existing `InputContract lexerS3`, MachineEntry and
ArtifactEntryFor, obtain `ir` with `entryStart lexerS3 a m = .ok ir` and
`RefinesAt lexerS3 image.model a ir initial`, plus the existing ABIFrame and
ReservedConstant conclusion for every completing run. RefinesAt requires
independent finite IR/machine fuels, identical checked Observation (counts,
consumed prefix, committed token/refusal fields), both access-safety claims,
immutable preservation, valid fetches, external return only on completion,
constant SP and restored link. It permits different private bytes and traces.
Sources: [RefinesAt](../../../../validator/Validator/Showcase/FragmentV1Relation.lean),
[Refines/Compatible/Coverage](../../../../validator/Validator/Showcase/FragmentV1Machine.lean).

[inferred] **Function-local:** define each mask nibble exactly as the five
byte predicates above, with lookahead from the same padded source. Require
`p < limit ≤ n` and the source descriptor of length n+64; derive these at
root call sites, rather than strengthen the headline or claim refinement over
arbitrary short helper buffers. Prove
cache rebuild, tag validity, initialized mask prefixes and cache-hit equality
for all contents and contractual lengths, including tails crossing n.
For mode k, the walker returns the least j in [p,limit] where its byte
predicate stops, or limit if none. Prove the nibble/ctz identity, nonzero case,
shift <64, boundary advance, clamp, no overflow, termination and read footprint.
Then refine frozen `F0008` / fn_945 ident_end exactly, not just its bounds.
For the changed digit, whitespace, quoted and newline loops in `F0016Z` /
fn_934 and `F0017Z` / fn_935, preserve exact cursor/escape/refusal outcomes
and continuations. Emit flattening, copy/literal cleanup and inlining still
need their own local substitutions, argument snapshots and alias proofs.

[inferred] **Whole-program:** derive every local precondition at its call site
from the frozen contracts; preserve token credits, initialized prefixes,
template-tail separation, indentation restoration, refusal suppression and
the 20-refusal consumed prefix. Partition the existing private frame among
compiled homes, temporaries, result slots and cache, with no overlap on any
active call path. Reset the cache tag before any read; caller scratch begins
uninitialized. Preserve the ABI, source/constant bytes, and exact public
effects. Compose the local refinements back to frozen lexerS3, then the
machine simulation. Re-establish the changed placement/coverage, literal
equalities, zero-admission/type pins and full file/loaded image equality.

[inferred] The present zero-return placeholder prevents simply reusing the
whole-program compile theorem for the patched image: those words do not
implement that placeholder's IR. A checked primitive/function-substitution
rule must connect the actual mask specification, five result slots, clobbers,
private footprint, relocation and continuation to the scalar simulation.
Alternatively give classification genuine lane IR semantics and lower them.
The hand stage needs S1/UTF-8-style word simulation, actual fetch/decode,
loop bounds, initialized stores, unaligned/padded loads, register frame,
and exact literal identity. Its 93 words have no new instruction forms, but
its persistent cache and stores add obligations absent from UTF-8's read-only
validator. Separately proved S1/UTF-8 theorems do not establish this bridge.

[observed] The current compiler rejects `lane128 local`; Symbolic rejects
lane128 homes/expressions/literals and Statements/CertificateStatements reject
executable lane memory. Allocation and many scalar simulation lemmas explicitly
exclude lanes. Sources: `FragmentV1Alloc/{Compiler,Symbolic,Statements}.lean`,
`FragmentV1/{Certificate,CertificateRecipes,CertificateStatements,Homes}.lean`.
[inferred] Lowering the lane surface needs 16-byte homes/temporaries, vector
locations and ABI/clobber rules, load/store and lane-operation recipes,
encoder/certificate cases, StateRel and initialized-byte/frame lemmas,
expression/statement/call/loop simulation, plus scalar extraction for masks.
Reuse S1/UTF-8's vector bridge lemmas and existing ISA encodings. Extend the
generic fragment compiler, not the frozen lexer specification. No table pools
are required by this classifier; use immediate splats/comparisons. This is a
reusable layer project, not removal of the compiler's rejection check alone.

[inferred] The full-input C array **cannot fit the canonical private region**;
its maximum is over 1,600 times that region. Enlarging it changes the frozen
entry contract. Borrowing output-tail storage would need a new lifetime/credit
argument and has not been measured here. The bounded cache is the prospective
canonical route. Clang's SP-changing code is only a ceiling (§11.8 decision 1).
The S1 shape rows also retain SHAPE's two tables for scalar fallback, so those
exact images cannot meet decision 7; an accepted splice must remove them and
prove an arithmetic fallback or its call-site unreachability. The table-free
vector IR forms avoid that known pool incompatibility.

## Proof price and comparison with the scalar route

[observed] Calibration, not new proof timings: §11.3's S1 first step took
~95 lane-minutes at both levels; the variant ~38. §11.6's whole UTF-8 proof
took ~97 lane-minutes, with a 37-minute word/composition lane and reusable
vector infrastructure. §11.7's S3 cost ~56 lane-hours: 23 generic simulation,
18.5 core IR, 6 helper summaries (16 helpers), 5 compiler/allocation/image;
split rows took 13–125 minutes and the generic estimate missed by about 4×.
§11.8's homes proof took **6.2 proof lane-hours across 13 lanes, 6–66 minutes
per row**, plus about one integration hour. The latter fell inside its 5–10 h
estimate, but required suspended-register and escaping-preparation repairs.

[inferred] Prices below are **additional lane-hours**, starting with proved
s4homes. They exclude its sunk 6.2 hours. The first four rows sum to **17–42 h**
of vector/program-specific work atop a proved scalar pipeline; this includes
the shape/refinement work that the measured program also needs. The combined
total adds remaining cheap recipes. Rows describing alternative routes overlap.

| Work | Lane-hours | Calibration / principal uncertainty |
|---|---:|---|
| Exact classifier/cache spec and hand-word proof | 3–8 | Several UTF-8-sized units; persistent stores, tag and tail framing |
| Checked primitive substitution and private partition | 3–8 | Roughly half to one homes layer; five results, continuations and clobbers |
| Walker, changed scan/root loops, cleanup/emit/inlining refinements | 9–22 | SHAPE's 7–17 h no-inline / 11–26 h all estimates; substantial S3 caller composition |
| Exact artifact, audit, deployment and review integration | 2–4 | Acceptance work, not a new measurement receipt |
| Remaining combined scalar recipes beyond homes | 5–14 | SEARCH's 10–20 total with the first layer now measured/proved; not precise subtraction |
| **Canonical combined form, total from homes** | **22–56** | Current measured combined candidate is slower than scalar all-combined |
| Additional register reuse for the postopt form | 20–45 | Overlaps the §11.8 28–60 h allocation branch; marginal allocation estimate |
| **Best measured IR/postopt form, total from homes** | **42–101** | Still misses both scalar all-postopt and arm (c) |
| Generic lane lowering instead of the two hand-stage rows | 22–50 reusable | A material share of S3's 23 h simulation plus allocation/certificate work |
| Lane-lowered combined alternative, including program/acceptance work | 38–90 | No runtime gain may be assumed from changing the proof route |
| S1 adapter/real-output bridge alone, if later measured worthwhile | 4–10 | SEARCH's bridge price; original step proof is reused |

[inferred] Uncertainty is **at least a factor of two**; hard generic rows may
repeat S3's 4× underestimate. Split attempts into homes-sized rows; reassess
at one lane-hour and stop at two absent recorded reusable progress (§11.5).
There is no credible priced guarantee that proving the present IR form will
also make it reach C parity. A faster walker/code shape must first be measured.
Scalar work already has a proved reusable homes layer and the fastest measured
IR composition. The present vector route adds a cache/primitive boundary while
retaining scalar cleanup/allocation costs, so it is not better on this evidence.

[inferred] SEARCH's “S4 done” requires an accepted algorithm change, including
an S1 composition change, to be ported and retuned in arm (b); pure lowering
changes do not. No new winner is accepted here. Arm (b)'s default does scalar
prefix-1 plus on-demand NEON scans, paired newline loads and identifier/punct
fusion. Its existing bulk feature is essentially the same whole-input mask
design tested here, with quote/escape/newline combined in its special mask.
Its classification remains inside the timed profile_lex call; prepare_input
only prepares storage and unused endpoint caches outside timing. The measured
bulk port is slower than default, so it supplies **no faster denominator**.
A differently tuned bounded-cache port could behave differently and remains
unmeasured. Official strongest-denominator timing still belongs to Studio A.

## Reproduction, checks and milestones

[observed] Run from the root, with the existing dev split and generated arm (c)
source available. `E=showcase/lexer/arm-d/experiments`; set LASER_CLI to a built
local laser binary when building arm (c). The driver never opens held-out paths.

```sh
python3 $E/vector.py controls
python3 $E/vector.py s1-build
for n in 0 4 16 64 -1; do python3 $E/vector.py ceiling-build --blocks "$n"; done
python3 $E/vector.py b-bulk
python3 $E/vector_ir.py export --inline
for n in 4 16 64; do
  python3 $E/vector_ir.py build --blocks "$n"
  python3 $E/vector_ir.py build --blocks "$n" --inline
  python3 $E/vector_ir.py check --blocks "$n"
done
python3 $E/vector_ir.py decode --blocks 64
python3 $E/vector_ir.py decode --blocks 64 --inline --pipeline postopt
PYTHONDONTWRITEBYTECODE=1 python3 - "$E" <<'PYCODE'
import sys
sys.path.insert(0, sys.argv[1])
import vector
vector.verify(vector.CONTROLS + vector.S1 +
    [n for n in vector.TWO_STAGE if n != 'vector-b-bulk'], 'all-final')
PYCODE
python3 $E/vector.py bench --session 1
python3 $E/vector.py bench --session 2
python3 $E/vector_summary.py
```

[observed] Verification commands/results (complete logs under `raw/vector-*`):

| Command / command family | Result |
|---|---|
| Release cargo builds for b, c, d; d with `ARM_D_IMAGE=s4homes`; restore default b/d | Pass; c uses the local built CLI; both d receipt/literal hooks pass |
| `vector.py s1-build` construction/build helpers; `check_splice.py raw/bins/vector-*s1` | Six images built and equal; all 84 original words in each of six linked extents |
| `vector.py ceiling-build --blocks N`, N=0/4/16/64/-1 | Five clang/Rust builds pass; no new crates |
| `vector_ir.py export --inline`, `build` for each cache/form | Both programs validate/compile; 12 patched images build |
| `vector.py verify` helpers and `vector.py b-bulk` | All 32 arms: 310 dev files, accepted cat, 32 golden spans equal; 29 harnesses also pass expected projections |
| `vector_ir.py check --blocks N`, N=4/16/64 | Each: 524,800 classifier calls / 2,624,000 scalar mask comparisons; total 7,872,000 masks; C checker builds with `-Wall -Wextra -Werror` |
| `vector_ir.py decode` (ordinary combined / inlined postopt, 64 blocks) | 6,940/6,940 and 7,315/7,315 code words decode |
| `vector.py bench --session 1/2`; `vector_summary.py` | 288/288 each, 576 final successes, zero failures; counts, rotations, hashes and unofficial flags checked |
| `LEAN_NUM_THREADS=1 lake build` in validator | Pass, 4,394 jobs; exact zero-admission S3 audit; standard three headline axioms; sampled peak 94,863,360 bytes |
| Same default build in validator-s4homes | Pass, 4,622 jobs; exact zero-admission audit; sampled peak 97,435,648 bytes |
| `python3 -m py_compile` on three new Python sources, explicit raw cache; `rustfmt --check` on new Rust source | Pass |
| `npm run check` | Pass, 22/22 caps regressions, issue format, 127 LLP docs / 2,624 refs / 4,807 tracked files; 4.61 seconds |
| `git diff --check`; protected-file/HEAD comparisons; new-file line/whitespace/link checks | Pass; 27 protected files compare equal, no existing tracked file changed; new sources below 1,500 lines |

[observed] Initial constructor exports needed a missing LoopAnn invariant/field
fix and replacement of unsupported integer division by a shift; the real S1
adapter needed numeric ADR relocation syntax. An initial combined IR failed
span equality as described above; no failed candidate was timed. The first
s4homes cargo build's kernel replay reported “cannot measure kernel replay
memory” after measuring ~1.64 GB. The unchanged retry passed. `ps` is restricted;
final build memory was sampled via libproc on recorded build PIDs/descendants.
No process approached 40 GB. Both default builds and all final receipt hooks
pass. These are retained failures/retries, not relaxed checks.

[observed] Eight created files: this report, `vector.py`, `vector_ir.py`,
`vector_summary.py`, `VectorWalk.lean`, `vector_ceiling.c`,
`vector_ceiling.rs`, `vector_stage_check.c`. No existing tracked file changed.
New files remain untracked because staging is forbidden in this lane; npm's
tracked-file check must be rerun by the orchestrator after adding them.
New files were separately checked for source/line limits, trailing whitespace,
local links and LLP anchors. Raw binary/image bindings are in vector-results.json.

[inferred] Choices beyond the brief: nibble masks and cache sizes; a shared C
walker with cold generated helpers and a byte-scanning control; inlined IR as
an additional form; five scalar result slots around a marked primitive stub;
conservative call protocol at that boundary; real-output fusion on no-inline
postopt; the existing Rust bulk feature as a port check; nine rounds/50 samples
and reversed order; independent scalar mask checks; the pricing ranges above.
Open: a winning canonical vector candidate, its primitive/IR proofs, a sound
general call-filter/dead-pass interaction, and official quiet-machine timing.
All requested measurement/pricing work is done; no correctness theorem,
lane lowering, accepted image, or held-out/S5 result is claimed.

[observed] UTC wall-clock milestones, 2026-10-26 (`date -u` start/end;
intermediate stamps retained in raw/vector-milestones.txt):

| Milestone | UTC |
|---|---|
| Start | 01:11:57 |
| S1 rows span-equal | 01:18:20 |
| C two-stage span-equal | 01:21:51 |
| Final IR two-stage span-equal | 01:36:33 |
| Earlier exploratory timing pair | 01:36:48–01:41:26 |
| Final timing session 1 | 01:41:40–01:43:58 |
| Final timing session 2 | 01:43:58–01:46:20 |
| VECTOR.md written | 01:52:34 |
| End | 01:54:44 |

[observed] Elapsed **42.78 minutes**, below the three-hour deadline.
