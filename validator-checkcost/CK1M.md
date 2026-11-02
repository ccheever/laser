# CK1M: mirror lowering once

[observed] Lane sc-ck1m, Studio B, 2026-11-02. Start 16:44:00 UTC;
hard stop 19:44:00 UTC. Starting revision `2e6b0aa12e1932c3325536227d37b607be54a7e6`.
No agents, commits, stash, clones, network or remote commands were used.
All delivered changes are in `validator-checkcost/`; raw evidence is in
`raw/ck1m/`. The only existing source edited is the library import in
`CheckCost.lean`.

[observed] The generic theorem is true without validation, allocation or
success premises. All **18 replacements have byte-identical statement spans**;
`Audit.lean` also confirms structural equality of their elaborated `Expr`s.
Every replacement and the generic theorem print only the standard axioms
`propext`, `Classical.choice`, `Quot.sound`.

[observed] Completed separate repetitions: **3/3**. Median original
family: **229.979108 kernel s**; replacement including every one-time helper:
**0.209947 s**, **1095.41×**. These are selection-mode kernel measurements,
not end-to-end fresh-replay timings.

[inferred] Charging the bridge once projects **217.119825 s**
of serial S3 fresh-replay saving: **2734.592849 s**
instead of 2,951.712674 s (1.0794× overall). An analogous
new lowered S3 image projects **1505.683485
kernel s** instead of 1,722.803310 s (1.1442×).
A layout-only dscan change with these snapshots already cached saves **0 s**
from this lever. These cases must not be conflated.

[observed] Governing context: [LLP 0010.002 §§1–3, stage 1m](../llp/0010.002-cheap-checking.plan.md#3-stages),
[PROFILE S3 Q3/Q6](../showcase/checking/PROFILE.md#s3-lexer-q2q6-sc-cc0b),
[CK1A](CK1A.md), LLP 0000, rules/RULES.md and rules/NOT-DOING.md.
The llp-orient and style skills were applied; foundation is empty.

[observed] `CheckCost/Mirror/Function.lean` proves:

```lean
CheckCost.Mirror.lowerFunctionState_eq
  (p : Program) (a : AllocationCandidate) (fn : Function) (fresh : Nat) :
  Certificate.lowerFunctionState p a fn fresh =
    (Lower.FragmentV1Alloc.lowerFunctionState p a fn fresh).map
      ConcreteCertificate.state
```

[observed] `Except.map` leaves exactly the same `CompileError` on failure.
On success, `state` maps reversed item/node/call lists and preserves `fresh`.
The stronger supporting `Related` theorem relates runs from every ordinary
initial state, preserving the returned value as well as mapping the state.

[observed] The definitions differ in names and nominal types, not algorithms.
`CertificateRecipes.lean:11–21` declares its own String labels and six-constructor
`Item`, while `FragmentV1Alloc/Symbolic.lean:12` imports `Encode.Item` and `Label`.
Each namespace separately declares `SymbolicNode`, `SymbolicCall`, `BuildState`,
`Context`, and (in its statement file) `Exits`. They share Program, Function,
allocation/frame/home types, Arm64 instructions and CompileError.
`context` and `exits` map the remaining nominal structures field for field.
The complete text from `abbrev LowerM` to the closing namespace is byte-equal
between Recipes/Symbolic; the text from `structure Exits` to the closing
namespace is byte-equal between the statement files. Their imports, namespace
headers and introductory prose differ. Hashes and the empty body diff are in
`definitions.json` / `definitions.diff`.

[observed] `Transport.lean` proves preservation of pure, bind, lifted Except
computations, errors, lists and ranges. `Recipes`, `Expressions`, `Statements`,
`Control`, and `Function` then prove the structural correspondences. Expressions
and statements recurse on syntax. The small tactics split only outer recipe
matches and elaborate ordinary proof terms; they confer no kernel trust.
`coverage.json` confirms every run's exact selected-name set and that the
new proofs reference no original mirror theorem; the generic theorem's stored
dependency closure contains no lexer literals. The replacement proof for
function NN is:

```lean
by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLoweredNN_eq]
  rfl
```

[observed] `generate.py` copies each original statement source span. The original
ordinary snapshot proofs remain dependencies and retain their cost. The spike
removes the second execution of the lowering, not its first checked execution.

[observed] Kernel costs below are medians of complete selected runs. The full
bridge includes all new supporting declarations and generated auxiliaries,
including safe tactic/notation definitions, and is charged once. Unselected
imported declarations are inserted without checking by the unchanged stage-0
profiler, modeling cached dependencies. They are never reported as checked. `import-delta.json` compares the spike
closure with stage 0: the only added modules are the nine Mirror modules;
no additional non-spike dependency is being left unpriced.

| Component | Median kernel s |
|---|---:|
| `CheckCost.Mirror.lowerFunctionState_eq` alone | 0.000876542 |
| `CheckCost.Mirror.lowerFunction_eq` alone | 0.005150083 |
| `CheckCost.Mirror.expression_eq` alone | 0.000072125 |
| `CheckCost.Mirror.statement_eq` alone | 0.000064125 |
| Entire bridge, all helpers once | 0.207625191 |
| 18 concrete replacements only | 0.002322040 |
| Combined replacement family | 0.209947231 |

[observed] Stored size: top `lowerFunctionState_eq` proof has
**439 distinct structural Expr nodes**;
its type has 38. The complete bridge's
366 stored theorems contain
99121 nodes when counted separately per theorem.
Bridge module oleans total **5862184 bytes**;
`Function.olean` is 310472 bytes and `Snapshots.olean`
is 55864 bytes. Olean sizes include definitions,
metadata and generated auxiliaries, not only proof values. `Inspect.lean`
reads stored terms without normalizing them; `terms.tsv` and `size.json`
preserve the counts. The original 18 mirror-module oleans total
146136 bytes; the bridge trades additional
stored proof/support for much less kernel computation.

[observed] Per-function medians; the new column excludes the shared bridge.

| Function | Original kernel s | New proof kernel s |
|---|---:|---:|
| lowered00 | 44.883191 | 0.000140417 |
| lowered01 | 11.435881 | 0.000127917 |
| lowered02 | 0.289410 | 0.000128125 |
| lowered03 | 0.145235 | 0.000130833 |
| lowered04 | 0.587130 | 0.000128166 |
| lowered05 | 0.208048 | 0.000135834 |
| lowered06 | 38.138288 | 0.000137750 |
| lowered07 | 1.887695 | 0.000137208 |
| lowered08 | 1.738478 | 0.000130625 |
| lowered09 | 5.003116 | 0.000116834 |
| lowered10 | 28.583378 | 0.000122416 |
| lowered11 | 0.122418 | 0.000096416 |
| lowered12 | 9.617335 | 0.000118542 |
| lowered13 | 0.418280 | 0.000110958 |
| lowered14 | 8.307223 | 0.000130666 |
| lowered15 | 1.263703 | 0.000133875 |
| lowered16 | 2.999021 | 0.000123042 |
| lowered17 | 74.574418 | 0.000148958 |

[observed] Separate runs alternate original/replacement three times. Every run
imports exactly `CheckCost.Mirror.Audit`, containing both variants, so import
closure is identical. Original selection charges all 36 additions, including
`snapshot_rfl` auxiliaries; replacement selection charges all 479 safe additions
in the new modules. All selected additions are checked, not just theorem heads.
Three additional paired runs select both families in each single process;
the profiler's stored-reference order interleaves them without changing its
implementation. Counted transitions are between original and new additions.

| Run | UTC start | Kernel s | Command s | Peak GB | Start uptime |
|---|---|---:|---:|---:|---|
| original-1 | 17:07:44 | 229.745156 | 243.207 | 24.405 | 9:07  8 users, load averages: 3.27 3.58 3.74 |
| replacement-1 | 17:11:48 | 0.208763 | 13.043 | 2.144 | 9:11  8 users, load averages: 4.25 3.99 3.87 |
| original-2 | 17:12:01 | 229.979108 | 243.118 | 24.406 | 9:12  8 users, load averages: 5.81 4.38 4.01 |
| replacement-2 | 17:16:05 | 0.209947 | 13.057 | 2.146 | 9:16  8 users, load averages: 4.53 4.38 4.09 |
| original-3 | 17:16:18 | 230.843208 | 244.074 | 24.406 | 9:16  8 users, load averages: 4.27 4.32 4.08 |
| replacement-3 | 17:20:23 | 0.210482 | 13.191 | 2.140 | 9:20  8 users, load averages: 4.25 4.51 4.23 |
| paired-1 | 17:20:45 | 228.982658 | 242.237 | 24.400 | 9:20  8 users, load averages: 3.88 4.41 4.20 |
| paired-2 | 17:24:47 | 227.171612 | 240.603 | 24.404 | 9:24  8 users, load averages: 4.28 4.40 4.25 |
| paired-3 | 17:28:48 | 229.208237 | 242.436 | 24.407 | 9:28  8 users, load averages: 4.08 4.27 4.23 |

[observed] Completed paired repetitions: 3/3.

| Paired run | Original s | Replacement s, bridge once | Factor | Transitions |
|---|---:|---:|---:|---:|
| paired-1 | 228.771586 | 0.211072 | 1083.86× | 60 |
| paired-2 | 226.959200 | 0.212412 | 1068.49× | 60 |
| paired-3 | 228.997226 | 0.211011 | 1085.24× | 60 |

[observed] The original family's median command time is 243.206927 s;
replacement median command time is 13.056971 s. This is about 18.63× for
this selection command, whose optimized run is dominated by loading the
unchanged environment and driver. The kernel-family factor excludes that
common overhead, as required by the measurement method.

[observed] Each run's JSON records exact expanded argv, UTC, start/end uptime,
command status, resource samples and SHA-256s of the selection and unchanged
`ReplayProfile.lean`. The macOS `time -l` wrapper's resource sysctl is denied;
its exit 1 is separate from the inner command status (wait4), which is zero
for every accepted run. Peak GB is sampled RSS, GB = 10⁹ bytes.
`*-load.json` records the side-build progress file and recent sc-ck1d metadata
and completed worker status files before and after each run. The side-build
file's last marker is `14:31:04 start validator-clean`; that marker alone does
not prove continued activity. These are exploratory measurements beside other
lane activity, not the otherwise-idle gate measurements.

[observed] An early failed development session briefly overlapped the next
build because its still-open tool session was advanced prematurely. This was
corrected: final build/replay drivers wait for each child and stop on failure.
All final measurement runs are serialized. Failed elaboration and rejected
kernel attempts are retained in the raw development logs and excluded from
all accepted costs and axiom claims.

[inferred] Projection arithmetic uses a sum of per-declaration medians,
**0.209315141 s**, rather than the
median combined run. Exactly the 36 S3 original additions are removed once
(217.329140413 s); every selected new addition is added once.
The ordinary lowering, all other proof weights and serial replay overhead
are unchanged. The stock fresh wall baseline was measured separately in
stage 0, so subtracting this kernel delta from it is a projection, not a new
fresh execution. No worker parallelism factor is applied. ZContract remains;
no fresh-replay peak-memory reduction is claimed.

[inferred] The independent stage-0 marginal selection gives the same-direction
cross-check: 1687.891103048 −
212.798936455 +
0.209315141 =
**1475.301481734 kernel s**.
The bridge is charged even though it could itself be cached on a later image.
The optimized full closure and an actual second lowered image were not replayed.

[observed] Predecessor search: `mirror-grep.txt` and `predecessors.json` record
all direct `Certificate.lowerFunctionState` families and source import closures.
The table counts inherited declarations once per target, not once per import.
Known seconds are the measured S3 subset only; S4Shape V2 has no stage-0 weights
in the available data. Shared rows must not be added across targets.

| Target source closure | S3 mirror functions | S4Shape mirror functions | Known old mirror kernel s |
|---|---:|---:|---:|
| `Validator.S3.Axioms` | 18 | 0 | 217.329140 |
| `S4Homes.Axioms` | 18 | 0 | 217.329140 |
| `S4Homes.Recipe.Headline` | 18 | 0 | 217.329140 |
| `S4Shape.V2.Axioms` | 18 | 18 | 217.329140 |
| `S4V2R.Axioms` | 18 | 18 | 217.329140 |
| `S6.Axioms` | 0 | 0 | 0.000000 |
| `SInline.Integration.Axioms` | 18 | 18 | 217.329140 |
| `SPromote.Integration.Axioms` | 18 | 18 | 217.329140 |
| `SClean.Integration.Axioms` | 18 | 18 | 217.329140 |
| `STune.Integration.Axioms` | 18 | 18 | 217.329140 |
| `SShape.Integration.Axioms` | 18 | 18 | 217.329140 |
| `SDscan.Integration.Axioms` | 18 | 18 | 217.329140 |
| `Layout.Dscan.Integration.Axioms` | 18 | 18 | 217.329140 |
| `S6Final.Axioms` | 18 | 18 | 217.329140 |

[inferred] The same theorem directly removes S4Shape V2's **18 local mirror
proofs** in `S4Shape/V2/Certificate/F00…F17.lean`: use the corresponding existing
`shapeLoweredNN_eq`. Its loop-preparation facts remain. This needs an import of
the generic theorem and byte-identical replacements; the theorem does not
need another specialization or proof of correspondence. Porting should put
the generic mapping/proof in a shared non-spike module, then update receipts.

[observed] S4Homes has no local Certificate lowerer snapshot family. It inherits
S3's 18, whose measured old cost is 217.329140 s. Its `R1/Lowered` and
`Recipe/R1/Lowered` have 18 snapshots each, using `lowerFunctionState nozeroWide`
and `recipeFunctionState atomicWide`, respectively. `S4V2R/V2/Stage`,
`S4V2R/Lite/Stage`, and `SInline/Stage` each add 18 configured recipe snapshots.
No stage-0 kernel weights for these configured families were found.

[inferred] Those configured families cannot use this equality. S4Homes adds
options to Context, changes home access width and omits initialization of
undefined locals. Its recipe expression emitter also changes literal/atomic
operand handling, including the depth-check boundary. Their emitted lists
actually differ from FragmentV1Alloc's. They need a correspondence to their
own configured syntactic lowerer, or a checked transformation of snapshots;
semantic equivalence alone does not establish these syntactic equalities.
Later promote/clean/tune/shape/dscan/layout packages inherit the two direct
mirror families but add no local Certificate function snapshot family.
Their own pass/certificate checks remain. The known union price is
217.329140 s for S3's 18, plus an unmeasured S4Shape 18; it is not that price
multiplied by the number of downstream packages. S6's surface-only audit
inherits neither family; S6Final's headline union inherits both.

[observed] Exact reproduction commands from the worktree root, with already-built
validator and CK1A dependencies. These drivers invoke Lake only with package
cwd and only as `lake env lean`; they never request a dependency build.
Every nested Lean/Lake command is guarded and sets both required thread variables.

```sh
python3 validator-checkcost/CheckCost/Mirror/generate.py
python3 validator-checkcost/CheckCost/Mirror/build.py
python3 validator-checkcost/CheckCost/Mirror/build.py CheckCost CheckCost.Lz4.Audit
python3 validator-checkcost/CheckCost/Mirror/inventory.py
python3 validator-checkcost/CheckCost/Mirror/replay.py
python3 validator-checkcost/CheckCost/Mirror/replay.py --paired
python3 validator-checkcost/CheckCost/Mirror/replay.py --deps
python3 validator-checkcost/CheckCost/Mirror/measure.py inspect validator-checkcost -- lake env lean --run CheckCost/Mirror/Inspect.lean ../raw/ck1m/terms.tsv
python3 validator-checkcost/CheckCost/Mirror/analyze.py
python3 validator-checkcost/CheckCost/Mirror/report.py
python3 validator-checkcost/CheckCost/Mirror/validate.py
python3 validator-checkcost/CheckCost/Mirror/report.py
python3 validator-checkcost/CheckCost/Mirror/validate.py
```

[observed] A replay expands to this command inside `validator-checkcost/`
(the measurement driver also wraps time/wait4 and records RSS/load):

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py ../raw/ck1m/TAG.log lake env lean --run ../showcase/checking/ReplayProfile.lean CheckCost.Mirror.Audit select:../raw/ck1m/VARIANT.selection ../raw/ck1m/TAG.tsv
```

[observed] Final validation: 8984 tracked existing
validator files match their starting hashes; the 18 copied source statement
spans regenerate byte for byte, and all source files are below 1,500 lines.
Python syntax and `git diff --check` pass. The preserved LZ4 audit still passes
263 comparisons. `npm run check` returns 0 with all new files
visible in the temporary index. Real-index staging returns
128: fatal: Unable to create '/Users/ccheever/projects/laser/.git/worktrees/sc-cc0/index.lock': Operation not permitted.
No commit is made; the orchestrator must stage in its writable Git context.
Exact gate environment/output are in `caps.json` / `caps.log`; validation
checks are in `validation.json`.

[observed] Exact temporary-index gate command:

```sh
GIT_INDEX_FILE=/Users/ccheever/projects/laser-lanes/sc-cc0/raw/ck1m/check.index GIT_OBJECT_DIRECTORY=/Users/ccheever/projects/laser-lanes/sc-cc0/raw/ck1m/check-objects GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects npm run check
```

[observed] Report generated 2026-11-02T17:35:04.445912+00:00.
