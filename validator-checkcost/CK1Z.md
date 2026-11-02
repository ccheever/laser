# CK1Z: frozen lexer contract, identical statement

[observed] Lane sc-ck1z, Studio B, 2026-11-02. Start 17:37:15 UTC;
hard stop 20:37:15 UTC. Required diagnosis finished 18:06:28 UTC;
deep frame probes finished 18:11:44 UTC. No agents, network, clones,
remote commands, stash, or commits. Existing validator and frozen lexer
sources are preserved. Only the existing sibling-library import changes.

[observed] Three interleaved pairs give **194.177433 → 114.429761 kernel s**
(**1.697×**) and **65.475 → 2.622 GB median peak RSS**.
Every new bridge, literal, generated helper, and proof in the replacement
closure is charged. The stored statement expressions compare structurally
equal; the source statement span also matches. The replacement's transitive
axioms are exactly `propext`, `Classical.choice`, `Quot.sound`.

[observed] The replacement has **16,104 measured kernel additions**.
Its slowest observed addition in the three comparison runs is **1.619088 s**,
`CheckCost.Contract.Statements.F17.tail_s0217._proof_1_1` (replacement-1). The maximum whole replacement-process
peak is **2.627 GB**, bounding every unit's
RSS below 8 GB. Every addition is below the approximately 3 s budget.

[observed] The preliminary full probe completed at 131.242993 kernel s, 16,104 additions, and 2.629 GB. An interim progress update read its unfinished trace; the three completed interleaved pairs above are the reported comparison.

[observed] Governing context: LLP 0000; [LLP 0010.002 §§1–3, stage 1z](../llp/0010.002-cheap-checking.plan.md#2-choices);
[PROFILE Q3/Q4 for both targets](../showcase/checking/PROFILE.md), CK1A and CK1M;
repository rules and scope fence. Applied `llp-orient` and `style`; foundation
is empty. No statement, `Program.validate`, `ProgramContract`, `Refines`,
replay tool, existing audit receipt, or repository gate was changed.

[observed] Diagnosis uses separate `decide +kernel` facts for all eleven
contract conjuncts, the validation header, and each function's frame/preflight,
frame/statement, and DAG checks. Every row below is an independent guarded
process. The statement row includes its own `staticFrame`; these rows overlap
and lose conversion-cache sharing, so their times and peaks cannot be added
to reconstruct the monolithic check. Peak = max(wait4, external samples),
in decimal GB. `diagnosis.json` and per-tag logs retain every observation.

| Contract conjunct | Kernel s | Peak GB |
|---|---:|---:|
| validate | 189.713745 | 64.496 |
| EntryShape | 0.026905 | 0.988 |
| maxInput | 0.000102 | 0.979 |
| paddingBytes | 0.000141 | 0.974 |
| paddingByte | 0.000214 | 0.979 |
| levelCount | 0.000139 | 0.978 |
| levelStride | 0.000124 | 0.975 |
| layout u8 | 0.004981 | 0.978 |
| layout Token | 0.007241 | 0.980 |
| layout Refusal | 0.005396 | 0.972 |
| layout Level | 0.005924 | 0.979 |

[observed] Validation-header probes; `header` also checks pool alignment, the u8 pool layout, and entry lookup.

| Probe | Kernel s | Peak GB |
|---|---:|---:|
| distinct_functions | 0.031820 | 0.991 |
| distinct_layouts | 0.003606 | 0.979 |
| distinct_constants | 0.000456 | 0.974 |
| layouts | 0.013032 | 0.981 |
| header | 0.048356 | 0.999 |

[observed] Per-function validation probes (each cell = kernel seconds / peak GB).

| Function | Locals | Frame + preflight | Frame + statement | DAG |
|---|---:|---:|---:|---:|
| trimmed_end | 126 | 2.708212 / 2.177 | 5.518918 / 3.269 | 0.018190 / 0.982 |
| space | 7 | 0.027786 / 0.986 | 0.040368 / 0.996 | 0.004414 / 0.974 |
| at | 6 | 0.018168 / 0.984 | 0.023360 / 0.984 | 0.004563 / 0.976 |
| letter | 15 | 0.051167 / 1.000 | 0.086490 / 1.014 | 0.006437 / 0.979 |
| digit | 7 | 0.019481 / 0.985 | 0.027412 / 0.984 | 0.006178 / 0.978 |
| declaration | 296 | 15.546190 / 6.825 | 31.592720 / 12.305 | 0.035567 / 0.993 |
| emit | 40 | 0.351185 / 1.141 | 0.380734 / 1.148 | 0.011567 / 0.980 |
| word | 29 | 0.166184 / 1.064 | 0.304136 / 1.133 | 0.010257 / 0.980 |
| ident_end | 68 | 0.826703 / 1.337 | 1.513913 / 1.650 | 0.015426 / 0.983 |
| vendor_end | 259 | 10.242559 / 5.083 | 21.629952 / 9.202 | 0.047890 / 0.999 |
| threshold_digit | 2 | 0.010314 / 0.980 | 0.019741 / 0.984 | 0.011669 / 0.982 |
| number_overflows | 131 | 2.093226 / 1.899 | 4.208113 / 2.736 | 0.029966 / 0.989 |
| frame | 10 | 0.035910 / 0.991 | 0.057516 / 1.003 | 0.013440 / 0.981 |
| template_end | 112 | 1.735733 / 1.701 | 3.382134 / 2.348 | 0.030082 / 0.989 |
| hex | 24 | 0.114807 / 1.036 | 0.206517 / 1.087 | 0.015754 / 0.983 |
| punct | 32 | 0.264797 / 1.109 | 0.502147 / 1.235 | 0.020019 / 0.984 |
| scan_line | 455 | 69.918288 / 23.233 | 94.528110 / 30.943 | 0.163874 / 1.053 |
| lex_spans | 375 | 19.431250 / 7.796 | 149.157247 / 44.057 | 0.263541 / 1.096 |

[observed] Additional frame probes; binding identities force every allocated cell/root field.

| Function | Probe | Kernel s | Peak GB |
|---|---|---:|---:|
| scan_line | local names | 27.044199 | 11.573 |
| scan_line | local/result kinds | 0.009261 | 0.979 |
| scan_line | binding identities | 32.482629 | 12.732 |
| lex_spans | local names | 16.095285 | 7.084 |
| lex_spans | local/result kinds | 0.007644 | 0.976 |
| lex_spans | binding identities | 18.046122 | 7.757 |

[observed] The compiled `calls` export finds **18 functions**, **29 call-site
occurrences**, **79 walk invocations/path prefixes including the 18 roots**,
and **61 leaf paths**, with call-site multiplicity. `lex_spans` has 31 visits /
24 leaves; `scan_line` has 21 / 15. All eighteen DAG probes together cost
0.708833 kernel s. The source extraction independently agrees on edge
multiplicities and counts; `graph.json` preserves Lean's ordered call lists.

[inferred] The large event comes from static-frame/name computation and
static checking, with repeated string searches. A visited-set DAG rewrite
would save less than one second for this IR. The independent name and
binding probes explain large components of the reduction working set;
we did not take a heap-object census. The 65 GB cannot be assigned to
specific live object classes from RSS samples, and independent peaks are
not additive. Later high RSS can include retained allocation.

[observed] `Keyed.lean` proves transport from numeric searches to the original
binding fold. Each candidate key carries a kernel-checked fingerprint equation.
A root hit checks its actual name; an empty numeric search soundly implies an
empty original search. **No fingerprint-injectivity assumption is used.**
Chunked distinct numeric name keys imply the original name distinctness.
The candidate local/cell sequence is checked against the original `locals.zipIdx`.
`staticFrame_eq_of` then proves equality with the complete original frame.

[observed] Generated getter facts avoid repeating the original string scans.
`Expressions.lean` proves scalar inference constructor equations by reflexivity;
these and getter facts reduce each statement unit before its remaining kernel
decision. Generic sequence/branch/loop/call lemmas and `validate_eq_parts`
compose every original check, including preflight and `checkDAG`.
`Final.lean` supplies every unchanged contract conjunct. The stored dependency
closure is checked to exclude the original `LaserFragment.program_contract` proof.

[observed] Generation produces 254 eight-local allocation cuts, 743 scalar
statement units, 29 isolated call checks, and 650 structural compositions.
An earlier split-only `declaration` slice cost 67.544898 kernel s
(`prototype05.*`); the numeric/getter route was chosen after profiling those
small decisions. Compiled graph/frame exports and Python generators propose
data only; every equation used by the replacement is checked in the kernel.

[observed] `ReplayProfile.lean` and stage 0's `measure.py` are unchanged.
Selection mode checks `module ZContract` for the original and every module
under `CheckCost.Contract` imported by `Audit` for the replacement.
Unselected imports are inserted without checking to model checked cached
dependencies. They are never reported as checked. Diagnostics and candidate
export tools are outside the replacement closure. All repetitions import
exactly the same `CheckCost.Contract.Audit`, without cache flushing or builds
between comparisons. Order: original-1, replacement-1, original-2,
replacement-2, original-3, replacement-3.

[observed] Run ledger. Each tag's JSON pins argv, UTC, uptime, inputs and RSS;
`TAG-load.json` records side-build progress and sc-ck1d metadata/status before
and after the run. Last markers alone do not establish process liveness.
The macOS `time -l` sysctl is denied, yielding wrapper status 1; the inner
wait4 command status is 0 for every reported completed Lean run.

| Run | UTC start | Kernel s | Command s | Peak GB | Start uptime | Side-build last marker |
|---|---|---:|---:|---:|---|---|
| original-1 | 2026-11-02T19:16:22.874863+00:00 | 205.676379 | 219.945 | 65.481 | 11:16  8 users, load averages: 6.84 6.76 6.53 | 19:02:20 start validator-s6final |
| replacement-1 | 2026-11-02T19:20:03.095018+00:00 | 112.740430 | 126.164 | 2.622 | 11:20  8 users, load averages: 6.17 6.57 6.51 | 19:02:20 start validator-s6final |
| original-2 | 2026-11-02T19:22:09.511220+00:00 | 193.029202 | 205.852 | 65.474 | 11:22  8 users, load averages: 5.16 6.24 6.40 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| replacement-2 | 2026-11-02T19:25:36.058339+00:00 | 114.429761 | 127.914 | 2.627 | 11:25  8 users, load averages: 4.08 5.24 5.93 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| original-3 | 2026-11-02T19:27:44.494327+00:00 | 194.177433 | 207.797 | 65.475 | 11:27  8 users, load averages: 4.50 4.97 5.73 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |
| replacement-3 | 2026-11-02T19:31:12.487064+00:00 | 118.542548 | 133.221 | 2.622 | 11:31  8 users, load averages: 4.54 4.67 5.42 | 19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished) |

[observed] Concurrent sc-ck1d progress is preserved verbatim per run.

| Run | Start last marker | End last marker |
|---|---|---|
| original-1 | 2026-11-02T19:07:47.180553+00:00 PID s3-w8 67502 | 2026-11-02T19:07:47.180553+00:00 PID s3-w8 67502 |
| replacement-1 | 2026-11-02T19:07:47.180553+00:00 PID s3-w8 67502 | 2026-11-02T19:20:05.984050+00:00 PID lz4-w1 78822 |
| original-2 | 2026-11-02T19:20:05.984050+00:00 PID lz4-w1 78822 | 2026-11-02T19:25:19.802265+00:00 PID lz4-w2 83728 |
| replacement-2 | 2026-11-02T19:25:19.802265+00:00 PID lz4-w2 83728 | 2026-11-02T19:25:19.802265+00:00 PID lz4-w2 83728 |
| original-3 | 2026-11-02T19:25:19.802265+00:00 PID lz4-w2 83728 | 2026-11-02T19:29:03.178179+00:00 PID lz4-w4 87287 |
| replacement-3 | 2026-11-02T19:29:03.178179+00:00 PID lz4-w4 87287 | 2026-11-02T19:32:01.772491+00:00 PID lz4-w8 90079 |

[observed] Stored inventory: 16,106 constants in new imported modules, including 9,607 theorems. The top contract value has 175 distinct structural Expr nodes; its type has 3. Per-declaration sizes are in `sizes.tsv`. Sums count structural nodes separately per declaration, not a global deduplicated heap.

| Stored declaration | Kind | Type nodes | Value nodes |
|---|---|---:|---:|
| `Validator.Showcase.FragmentV1.checkStmt.eq_def` | theorem | 850 | 7823 |
| `CheckCost.Contract.Statements.F17.checked_s0242` | theorem | 29 | 2551 |
| `CheckCost.Contract.Statements.F06.checked_s0011` | theorem | 29 | 2330 |
| `CheckCost.Contract.Statements.F17.checked_s0194` | theorem | 29 | 2284 |
| `CheckCost.Contract.Statements.F17.checked_s0238` | theorem | 29 | 2280 |
| `CheckCost.Contract.Statements.F00.checked_s0014` | theorem | 29 | 2278 |
| `CheckCost.Contract.Statements.F13.checked_s0017` | theorem | 29 | 2197 |
| `CheckCost.Contract.Statements.F09.checked_s0035` | theorem | 29 | 2128 |

[observed] The new imported oleans total 95,842,944 bytes. This includes metadata/code as well as stored terms. Kernel-addition kinds: def=6,496, inductive=1, theorem=9,607.

[inferred] The serial fresh-replay projection removes each stage-0 original
`ZContract` addition once and adds the median complete replacement once.
Every other stage-0 cost stays fixed. It mixes recorded load conditions and
is not a controlled end-to-end speedup measurement. This serves T2; a
same-source T1 with the contract already checked saves zero from this lever.

| Target | Recorded stock fresh s / GB | Old contract kernel s removed | New kernel s charged | Projected serial fresh s |
|---|---:|---:|---:|---:|
| S3 | 2951.713 / 65.830 | 183.843790 | 114.429761 | 2882.299 |
| LZ4 | 413.606 / 64.620 | 182.337655 | 114.429761 | 345.698 |

[observed] The substitution replay imports the headline plus `Final`, checks
every module except `ZContract`, and charges all new modules. The old contract
constants are inserted unchecked while the byte-identical replacement type
is independently proved. This measures the projected remaining closure and
new proof together; it is **not** stock `leanchecker --fresh` on a ported tree.
The CK1A decode and CK1M mirror replacements are not applied in these
headline projections; the runs isolate CK1Z.

| Substitution replay | Kernel s | Command s | Peak GB | Status |
|---|---:|---:|---:|---|
| s3-substitution | 2874.728 | 2901.014 | 26.683 | passed |
| lz4-substitution | 326.420 | 339.340 | 3.434 | passed |

[observed] The S3 substitution closure adds 62 modules, all under `CheckCost.Contract`; additional non-spike modules: [].

[observed] `s3-substitution` starts 2026-11-02T19:35:25.114735+00:00; uptime `11:35  8 users, load averages: 5.35 5.05 5.40`; side-build marker `19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished)`; sc-ck1d marker `2026-11-02T19:34:34.864947+00:00 ALL MEASUREMENTS COMPLETE`. End conditions are preserved in its JSON/load log.

[observed] `lz4-substitution` starts 2026-11-02T20:23:53.742261+00:00; uptime `12:23  8 users, load averages: 2.99 3.16 3.33`; side-build marker `19:20:22Z SIGCONT lake 57258 lean 75966 (8-worker run + 1z original replay finished)`; sc-ck1d marker `2026-11-02T19:34:34.864947+00:00 ALL MEASUREMENTS COMPLETE`. End conditions are preserved in its JSON/load log.

[inferred] One concrete port puts the proof-only helpers under
`showcase/lexer/fragment/ir/ZContract/`, adapts their module names, replaces
`ZContract.lean`'s proof/imports, and extends the frozen-library globs in
`validator/lakefile.toml`. The original validator, contract, program, and
headline statement constants stay unchanged. A port must remeasure any small
wrapper declaration added to preserve the public theorem name.

[observed] `Validator.S3.SourceAudit` hashes the frozen file. The affected
receipt inventory is `affected-receipts.json`: the 12 literal receipts for
S3, s4homes, s4recipe, s4lite, s4v2, inline, promote, clean, tune, shape,
dscan and layout, plus the shared S6 audit receipt. [inferred] A port must
rebuild compiled source-audit snapshots and dependent objects, regenerate
those literal receipts with the existing executables, then refresh the
associated per-image audit receipts, the shared S6 receipt, and affected
directory-hash manifests using the existing audit commands. This spike
refreshes none of them; the frozen program's data and image words do not change.

[observed] Exact directly affected receipt paths, relative to
`showcase/lexer/arm-d/image/`:

| Receipt | Paths |
|---|---|
| Literal | `literal-receipt.json`, `clean/literal-receipt.json`, `dscan/literal-receipt.json`, `inline/literal-receipt.json`, `layout/literal-receipt.json`, `promote/literal-receipt.json` |
| Literal | `s4homes/literal-receipt.json`, `s4lite/literal-receipt.json`, `s4recipe/literal-receipt.json`, `s4v2/literal-receipt.json`, `shape/literal-receipt.json`, `tune/literal-receipt.json` |
| Shared S6 audit | `s6/audit-receipt.json` |

[observed] Exact reproduction, from the worktree root. Dependencies are
already built. Every nested Lean/Lake invocation is serial, package-cwd,
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, beneath the required external guard.
Build scripts invoke only `lake env lean -o` for this sibling package;
they never ask Lake to rebuild `validator/`. Original checks use 90 GB.
The expanded guard command and all input hashes are in each tag's JSON.
The scripts retain this lane's original deadlines by default; set
`CC0_DEADLINE_UTC` to a future ISO UTC timestamp for a later reproduction.

```sh
python3 validator-checkcost/CheckCost/Contract/build.py CheckCost.Contract.Parts CheckCost.Contract.Export
python3 validator-checkcost/CheckCost/Contract/measure.py graph-export validator-checkcost -- lake env lean --run CheckCost/Contract/Export.lean
python3 validator-checkcost/CheckCost/Contract/build.py CheckCost.Contract.Diagnose CheckCost.Contract.Conjuncts CheckCost.Contract.FrameDiagnosis
python3 validator-checkcost/CheckCost/Contract/diagnose.py
python3 validator-checkcost/CheckCost/Contract/diagnose.py localsDistinct16 localKinds16 bindingPairs16 localsDistinct17 localKinds17 bindingPairs17
python3 validator-checkcost/CheckCost/Contract/generate.py
python3 validator-checkcost/CheckCost/Contract/build.py
python3 validator-checkcost/CheckCost/Contract/replay.py
python3 validator-checkcost/CheckCost/Contract/replay.py --deps
python3 validator-checkcost/CheckCost/Contract/measure.py inspect validator-checkcost -- lake env lean --run CheckCost/Contract/Inspect.lean ../raw/ck1z/sizes.tsv
python3 validator-checkcost/CheckCost/Contract/build.py CheckCost.Lz4.Audit CheckCost.Mirror.Audit
python3 validator-checkcost/CheckCost/Contract/substitute.py s3
python3 validator-checkcost/CheckCost/Contract/substitute.py lz4
python3 validator-checkcost/CheckCost/Contract/analyze.py
python3 validator-checkcost/CheckCost/Contract/results.py
python3 validator-checkcost/CheckCost/Contract/report.py
python3 validator-checkcost/CheckCost/Contract/validate.py
python3 validator-checkcost/CheckCost/Contract/report.py
```

[observed] Validation: 9,380 protected files retain their starting SHA-256s; source generation is byte reproducible; all sources remain below 1,500 lines; Python syntax, diff checks and both existing Lz4/Mirror structural audits pass. `npm run check` returns 0 with new files visible through a temporary index. Real-index `git add` returns 128; its exact output is in `git-add.log`. No commit is made. Validation errors: [].

[observed] The sandbox blocks the external worktree index lock. The orchestrator must stage the delivered files in its writable Git context.

[observed] Report generated 2026-11-02T20:29:57.250682+00:00.
