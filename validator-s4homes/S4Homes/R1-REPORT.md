# R1 exact configured compilation

[observed] **Closed.** `Validator.Lower.FragmentV1.S4Homes.R1.lexer_compiles` in [R1.lean](R1.lean) proves exactly:

```lean
(compiler nozeroWide).compile_with lexerS3 lexerAllocation = .ok S4Homes.lexerImage
```

[observed] `R1.lexerImage_eq` also identifies the checked snapshot with the original irreducible image. Both theorem axiom reports contain only `propext`, `Classical.choice`, `Quot.sound`. Every retained new Lean module builds. There are no new admissions, axioms, or `native_decide` uses. Original `Attempt.lean` remains untouched and still contains the three provisional lane rows pending orchestrator integration.

[observed] Integration: add `import S4Homes.R1.Actual` to `Attempt.lean`, then replace only R1's `sorry` with this line:

```lean
  exact configured_compiles% lexerImage
```

[observed] The same line is checked by an example in the parent `S4Homes` namespace at the end of `R1.lean`. Import `Actual`, which is independent of `Attempt`; importing the root proof module into `Attempt` would create a cycle. **Interface requests: none.** No shared definition needs changing.

[observed] Export: the actual original image equals the checked snapshot's words at runtime. Independent Python assertions pin **11,542 words / 46,168 bytes**, SHA-256 **`650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c`**, exactly session 1's export. Code contains 11,464 words; the pool occupies 78 words. No expected digest or frozen input changed.

## Scope, files and reuse

[observed] Created 116 Lean modules: `S4Homes/R1.lean`; 18 `R1/Lowered/F*.lean`; 18 `R1/Labelled/F*.lean`; 18 `R1/Resolved/F*.lean` and 23 `R1/Resolved/Blocks/*.lean`; 23 `R1/Encoded/F*.lean`; and 15 stage/helper/export modules listed in the measurements table. This report is the only new prose file. Git reports only `R1.lean`, `R1/`, and this report as untracked additions. No tracked source, shared S4 module, package configuration, S3 source/receipt/image, or frozen IR changed. No commit, index operation, remote command, or subagent was used. `precompileModules = false` is unchanged.

[observed] Reused S3's `Snapshots.lean` data quotation and kernel-checked `snapshot_rfl`; `ResolutionSnapshot.lean` label/instruction/node/call quotation; allocator, `lexer_check`, `lexer_entryShape`, and `lexerS3_programContract`; shared resolver and layout; `encodeInstructions_append_ok`, `firstPass_instructions`, `secondPass_instructions`, `decodePrefix_append`, and `encodeInstructions_decodePrefix`; `FastPlacement` and its soundness theorem; `checkedImage_of_placement` and `withAllocation_eq`. The configured per-function snapshots and options-aware compilation assembly mirror S3's structure. No original S3 source was edited.

[inferred] Governing context is current/Draft LLP 0002.003 §§11.5, 11.7, 11.8 and `showcase/SEARCH.md`, `showcase/LOWERING.md`; foundation is empty. The proof retains the frozen source, all compiler checks and the proved S3 incumbent. Hand-off to another documentation skill: none.

[inferred] Decisions beyond the brief: keep the staged snapshot named `R1.lexerImage` and prove the bridge to the existing image; use S3's 1,024-item / 256-node resolution chunks and 512-instruction encoding chunks, with 200 entries in the final encoding block; parameterize the generic compilation assembly by lowering options; use an extracted view for the irreducible-image bridge; use OS `getrusage` when the requested time utility cannot print RSS.

[observed] `Actual.lean` constructs a generic view by replacing the staged compiler expression in the original definition with a parameter. It copies the original reduction hint so the kernel unfolds the two definitions together, checks their reflexivity equality through ordinary `addDecl`, then uses congruence and the proved `candidate_compiles` equation. It adds no axiom, execution assumption, evaluator oracle, override, or kernel-check bypass. The final exact theorem checks in 1.58 seconds / 1,851,244,544 bytes RSS, including the integration-line example.

## Verification

[observed] All commands ran from this worktree; Lake builds were foreground subprocesses. Raw logs, binary export, diagnostic drafts and the timing runner are ignored under `showcase/lexer/arm-d/experiments/raw/sc-s4hr1/`; no process apparatus was installed.

| Command | Result |
|---|---|
| `lake build <module>` from `validator-s4homes/`, once for each module in the table, under the foreground `/usr/bin/time -l` wrapper and `LEAN_NUM_THREADS=1` | All 116 retained modules pass. Final root: 3,264 jobs; both exact theorem axiom reports standard three only. |
| `lake env lean --run S4Homes/R1/Export.lean` from `validator-s4homes/` | Pass: actual/snapshot word equality; 11,542 words / 46,168 bytes; 5.88 s, 1,933,426,688 bytes peak RSS. |
| Independent Python `len` and `hashlib.sha256` assertions on `raw/sc-s4hr1/export/compiler.bin` | Pass: 46,168 bytes and exact session-1 SHA above. |
| `lake build` from `validator/` | Pass: 4,394 jobs, 166.12 s, 3,014,459,392 bytes peak RSS. `Validator.S3.Axioms`: zero admissions, 26,632 reachable declarations without project overrides, 127 owned declarations without direct admissions or added axioms, 1,501 Lean sources audited. |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass: unchanged S3 17,785 words / 71,140 bytes; SHA-256 `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`. |
| `npm run check` | Pass: 22/22 cap regressions; issue format; 127 LLP documents / 2,247 refs / 4,251 tracked files; zero errors, 4.56 s (final rerun). The orchestrator must rerun after staging the new files. |
| `git diff --check`; `git diff --exit-code -- validator <all six shared S4 files> showcase/lexer/fragment/ir` | Pass; tracked sources unchanged. |
| Python assertions over all retained new Lean sources and their final build records | Pass: all 116 have successful measured builds, no file over 1,500 lines, no trailing whitespace; no admission/native-decide tokens; all new LLP anchors resolve. |

[observed] No held-out inputs were read, no timing benchmark was run, and no accepted S4 refinement or receipt is claimed. R3/R4 and their provisional admissions are outside this lane. A full fresh S3 `leanchecker` replay was not run; the requested warm default build and its admission/source audit passed.

## Failures, resource stops and corrections

[observed] The first final encoding slice copied S3's non-terminal size (512), thus included pool words after the 200 remaining code words. Kernel checking rejected it in 2.67 s / 2,320,318,464 bytes. Restricting the final slices to 200 fixed it. The complete encoding assembly passed at `22:20:11Z`.

[observed] The first naive image bridge triggered closed-compiler reduction. The foreground monitor interrupted its owned Lean child at `2026-10-25T22:22:51Z`, peak **40,058,454,016 bytes**, 85.19 s; no detached child remained. A subsequent manual signal found the child had already exited. Later bridge diagnostics stopped at an 8 GB bound. Delta/generalization and direct definition-reflexivity probes were not accepted proofs; their failed drafts are confined to raw evidence. The final extracted-view bridge replaces them. No successful compiler-stage module exceeded **25,390,137,344 bytes** (23.646 GiB, `Labelled.F17`).

[observed] Small diagnostic/elaborator errors were corrected: a reserved `prefix` identifier; command/term `liftIO` ambiguity; ambiguous `mkConst`; `Expr.abstract` only abstracting free variables (replaced by syntactic replacement through a fresh local); generated declarations needing the enclosing theorem's permitted name prefix (fixed with `mkAuxDeclName`); and an R1-qualified theorem resolving a bare image name to the snapshot (fixed by qualification and a separate same-namespace example). These failures supplied no accepted theorem or axiom.

[observed] Serialization deviation: the 1.68-second final root rebuild at `22:50:08Z` was mistakenly launched while the final default Lake build was still active. It finished with the namespace error; the corrected root was rerun only after the default build finished, at `22:52:19Z`. No detached session or process-group launch was used. All memory interruptions targeted the foreground runner's recorded descendants.

## UTC milestones

| Milestone | Timestamp / result |
|---|---|
| Start, `date -u` | `2026-10-25T21:51:45Z` |
| First per-function snapshot starts | `21:53:12Z`, foreground log creation timestamp |
| First per-function snapshot builds, observed with `date -u` | `21:54:21Z` (first build 52.92 s; instrumented rebuild 48.21 s / 15,488,204,800 bytes) |
| All lowered/labelled/resolved/image snapshots, `date -u` | `22:18:15Z`; last image snapshot build ended `22:18:05Z` |
| All checked encoding | `22:20:11Z` |
| Staged `candidate_compiles` | `22:21:26Z` |
| Exact original-image `lexer_compiles` | `22:48:18Z`; `date -u` observation `22:49:08Z` |
| Final exact theorem and insertion-line example | `22:52:21Z` |
| One-hour reassessment written | `22:52:06Z` (below) |
| End | Recorded at the end of this report. |

## One-hour reassessment — 2026-10-25T22:52:06Z

[observed] Closed: all 18 lowered and 18 resolved function snapshots; labels/pools; all 23 checked-encoding blocks; layout and placement; `candidate_compiles`; the exact theorem against the original irreducible `S4Homes.lexerImage` (standard three axioms, first successful build `22:48:18Z`); actual/snapshot runtime word equality and session-1 length/hash assertions; S3 literal receipt; repository checks (22/22 cap regressions, 127 LLP documents, 2,247 refs, 4,251 tracked files, zero errors). No mathematical goal remains open.

[observed] Open verification: finish the warm default S3 build; recheck the root module after adding a same-namespace insertion-line example; finish the full measurements/report. The root rewrite briefly failed because a theorem declared with an `R1.` prefix resolves bare `lexerImage` to the snapshot; the exact named theorem now qualifies `S4Homes.lexerImage`, and the insertion-line example uses the parent namespace.

[inferred] Revised remaining estimate: 10–20 minutes, dominated by the final default build and report. No shared interface changes requested. The first bridge attempt was automatically interrupted at 40,058,454,016 bytes; subsequent diagnostic probes used an 8 GB stop. Successful per-stage maximum is 25,390,137,344 bytes.

## Per-module build measurements

[observed] Each row is a successful foreground `lake build <Module>` from `validator-s4homes/`, with the printed `/usr/bin/time -l` real time. The utility exits 1 after the time line because the sandbox denies `sysctl kern.clockrate`, so it cannot print RSS. The synchronous wrapper separately records the actual Lake exit status and `resource.getrusage(RUSAGE_CHILDREN).ru_maxrss` in macOS bytes. Direct libproc sampling supplies the memory-stop guard; `ps` is denied. Successful Lake exit status is 0 for every row. Values include Lake startup and warm dependency loading; shared Studio B measurements are unofficial. Exact raw records are `<Module>.json` and `<Module>.log` in the ignored evidence directory.

| Module | Real seconds | Peak RSS bytes | GiB |
|---|---:|---:|---:|
| `S4Homes.R1` | 1.58 | 1,851,244,544 | 1.724 |
| `S4Homes.R1.Actual` | 1.28 | 1,686,716,416 | 1.571 |
| `S4Homes.R1.Compilation` | 1.04 | 1,670,922,240 | 1.556 |
| `S4Homes.R1.CompilerProof` | 0.39 | 483,295,232 | 0.450 |
| `S4Homes.R1.Encoded.F00` | 3.89 | 2,520,465,408 | 2.347 |
| `S4Homes.R1.Encoded.F01` | 3.67 | 2,469,330,944 | 2.300 |
| `S4Homes.R1.Encoded.F02` | 3.45 | 2,461,138,944 | 2.292 |
| `S4Homes.R1.Encoded.F03` | 3.66 | 2,506,801,152 | 2.335 |
| `S4Homes.R1.Encoded.F04` | 3.89 | 2,548,678,656 | 2.374 |
| `S4Homes.R1.Encoded.F05` | 3.13 | 2,423,111,680 | 2.257 |
| `S4Homes.R1.Encoded.F06` | 3.35 | 2,470,510,592 | 2.301 |
| `S4Homes.R1.Encoded.F07` | 3.10 | 2,384,035,840 | 2.220 |
| `S4Homes.R1.Encoded.F08` | 3.03 | 2,390,654,976 | 2.226 |
| `S4Homes.R1.Encoded.F09` | 3.46 | 2,517,729,280 | 2.345 |
| `S4Homes.R1.Encoded.F10` | 3.89 | 2,622,242,816 | 2.442 |
| `S4Homes.R1.Encoded.F11` | 2.90 | 2,416,279,552 | 2.250 |
| `S4Homes.R1.Encoded.F12` | 3.67 | 2,574,876,672 | 2.398 |
| `S4Homes.R1.Encoded.F13` | 4.12 | 2,701,115,392 | 2.516 |
| `S4Homes.R1.Encoded.F14` | 4.00 | 2,678,915,072 | 2.495 |
| `S4Homes.R1.Encoded.F15` | 3.24 | 2,507,177,984 | 2.335 |
| `S4Homes.R1.Encoded.F16` | 4.09 | 2,677,587,968 | 2.494 |
| `S4Homes.R1.Encoded.F17` | 4.09 | 2,716,352,512 | 2.530 |
| `S4Homes.R1.Encoded.F18` | 3.88 | 2,627,108,864 | 2.447 |
| `S4Homes.R1.Encoded.F19` | 4.07 | 2,685,337,600 | 2.501 |
| `S4Homes.R1.Encoded.F20` | 4.07 | 2,714,861,568 | 2.528 |
| `S4Homes.R1.Encoded.F21` | 3.79 | 2,653,978,624 | 2.472 |
| `S4Homes.R1.Encoded.F22` | 2.67 | 2,324,004,864 | 2.164 |
| `S4Homes.R1.Encoded` | 6.91 | 2,895,839,232 | 2.697 |
| `S4Homes.R1.EncodingProof` | 1.17 | 1,654,603,776 | 1.541 |
| `S4Homes.R1.Export` | 2.79 | 1,843,576,832 | 1.717 |
| `S4Homes.R1.FastPlacement` | 32.24 | 11,203,592,192 | 10.434 |
| `S4Homes.R1.ImageSnapshot` | 1.27 | 1,657,618,432 | 1.544 |
| `S4Homes.R1.Labelled.F00` | 37.65 | 13,169,573,888 | 12.265 |
| `S4Homes.R1.Labelled.F01` | 17.03 | 6,848,217,088 | 6.378 |
| `S4Homes.R1.Labelled.F02` | 2.23 | 1,892,139,008 | 1.762 |
| `S4Homes.R1.Labelled.F03` | 1.93 | 1,786,298,368 | 1.664 |
| `S4Homes.R1.Labelled.F04` | 3.12 | 2,263,859,200 | 2.108 |
| `S4Homes.R1.Labelled.F05` | 2.15 | 1,893,335,040 | 1.763 |
| `S4Homes.R1.Labelled.F06` | 39.79 | 13,611,188,224 | 12.676 |
| `S4Homes.R1.Labelled.F07` | 6.37 | 3,330,129,920 | 3.101 |
| `S4Homes.R1.Labelled.F08` | 5.73 | 3,035,283,456 | 2.827 |
| `S4Homes.R1.Labelled.F09` | 10.19 | 4,462,460,928 | 4.156 |
| `S4Homes.R1.Labelled.F10` | 37.56 | 12,800,081,920 | 11.921 |
| `S4Homes.R1.Labelled.F11` | 3.12 | 1,907,490,816 | 1.776 |
| `S4Homes.R1.Labelled.F12` | 20.44 | 7,723,532,288 | 7.193 |
| `S4Homes.R1.Labelled.F13` | 4.51 | 2,331,131,904 | 2.171 |
| `S4Homes.R1.Labelled.F14` | 17.86 | 6,658,424,832 | 6.201 |
| `S4Homes.R1.Labelled.F15` | 6.24 | 2,898,329,600 | 2.699 |
| `S4Homes.R1.Labelled.F16` | 11.69 | 4,725,538,816 | 4.401 |
| `S4Homes.R1.Labelled.F17` | 80.75 | 25,390,137,344 | 23.646 |
| `S4Homes.R1.LayoutProof` | 41.63 | 12,156,780,544 | 11.322 |
| `S4Homes.R1.LexerData` | 22.96 | 2,578,251,776 | 2.401 |
| `S4Homes.R1.Lowered.F00` | 48.21 | 15,488,204,800 | 14.425 |
| `S4Homes.R1.Lowered.F01` | 13.37 | 5,346,574,336 | 4.979 |
| `S4Homes.R1.Lowered.F02` | 1.59 | 1,535,344,640 | 1.430 |
| `S4Homes.R1.Lowered.F03` | 1.28 | 1,464,303,616 | 1.364 |
| `S4Homes.R1.Lowered.F04` | 1.70 | 1,650,065,408 | 1.537 |
| `S4Homes.R1.Lowered.F05` | 1.37 | 1,491,779,584 | 1.389 |
| `S4Homes.R1.Lowered.F06` | 39.61 | 13,697,105,920 | 12.756 |
| `S4Homes.R1.Lowered.F07` | 3.02 | 2,064,252,928 | 1.922 |
| `S4Homes.R1.Lowered.F08` | 2.77 | 2,040,905,728 | 1.901 |
| `S4Homes.R1.Lowered.F09` | 5.84 | 3,101,605,888 | 2.889 |
| `S4Homes.R1.Lowered.F10` | 29.53 | 10,780,590,080 | 10.040 |
| `S4Homes.R1.Lowered.F11` | 1.49 | 1,475,395,584 | 1.374 |
| `S4Homes.R1.Lowered.F12` | 10.84 | 4,600,872,960 | 4.285 |
| `S4Homes.R1.Lowered.F13` | 1.81 | 1,583,529,984 | 1.475 |
| `S4Homes.R1.Lowered.F14` | 9.31 | 4,107,583,488 | 3.825 |
| `S4Homes.R1.Lowered.F15` | 2.36 | 1,891,450,880 | 1.762 |
| `S4Homes.R1.Lowered.F16` | 3.91 | 2,426,503,168 | 2.260 |
| `S4Homes.R1.Lowered.F17` | 77.89 | 23,811,440,640 | 22.176 |
| `S4Homes.R1.Lowered` | 0.94 | 1,445,724,160 | 1.346 |
| `S4Homes.R1.Resolution` | 1.05 | 1,538,146,304 | 1.433 |
| `S4Homes.R1.ResolutionSnapshot` | 0.94 | 1,451,425,792 | 1.352 |
| `S4Homes.R1.Resolved.Blocks.F00C00` | 26.76 | 9,413,378,048 | 8.767 |
| `S4Homes.R1.Resolved.Blocks.F00C01` | 23.42 | 7,998,881,792 | 7.450 |
| `S4Homes.R1.Resolved.Blocks.F00C02` | 24.05 | 8,467,316,736 | 7.886 |
| `S4Homes.R1.Resolved.Blocks.F00C03` | 24.97 | 8,278,376,448 | 7.710 |
| `S4Homes.R1.Resolved.Blocks.F00C04` | 20.01 | 6,930,677,760 | 6.455 |
| `S4Homes.R1.Resolved.Blocks.F00C05` | 2.87 | 1,805,959,168 | 1.682 |
| `S4Homes.R1.Resolved.Blocks.F06C00` | 28.36 | 9,940,828,160 | 9.258 |
| `S4Homes.R1.Resolved.Blocks.F06C01` | 33.21 | 10,888,134,656 | 10.140 |
| `S4Homes.R1.Resolved.Blocks.F06C02` | 32.78 | 10,851,975,168 | 10.107 |
| `S4Homes.R1.Resolved.Blocks.F06C03` | 23.55 | 8,606,072,832 | 8.015 |
| `S4Homes.R1.Resolved.Blocks.F06C04` | 2.44 | 1,736,015,872 | 1.617 |
| `S4Homes.R1.Resolved.Blocks.F10C00` | 33.22 | 11,272,044,544 | 10.498 |
| `S4Homes.R1.Resolved.Blocks.F10C01` | 33.81 | 11,341,086,720 | 10.562 |
| `S4Homes.R1.Resolved.Blocks.F10C02` | 33.32 | 10,988,683,264 | 10.234 |
| `S4Homes.R1.Resolved.Blocks.F10C03` | 9.33 | 3,919,626,240 | 3.650 |
| `S4Homes.R1.Resolved.Blocks.F17C00` | 29.21 | 9,987,702,784 | 9.302 |
| `S4Homes.R1.Resolved.Blocks.F17C01` | 29.96 | 9,916,547,072 | 9.236 |
| `S4Homes.R1.Resolved.Blocks.F17C02` | 33.03 | 10,089,480,192 | 9.397 |
| `S4Homes.R1.Resolved.Blocks.F17C03` | 35.50 | 10,465,722,368 | 9.747 |
| `S4Homes.R1.Resolved.Blocks.F17C04` | 33.61 | 10,174,464,000 | 9.476 |
| `S4Homes.R1.Resolved.Blocks.F17C05` | 26.44 | 8,028,028,928 | 7.477 |
| `S4Homes.R1.Resolved.Blocks.F17C06` | 3.87 | 1,891,401,728 | 1.762 |
| `S4Homes.R1.Resolved.Blocks.F17C07` | 4.11 | 1,905,328,128 | 1.774 |
| `S4Homes.R1.Resolved.F00` | 2.67 | 1,784,578,048 | 1.662 |
| `S4Homes.R1.Resolved.F01` | 40.24 | 13,262,667,776 | 12.352 |
| `S4Homes.R1.Resolved.F02` | 3.44 | 2,125,774,848 | 1.980 |
| `S4Homes.R1.Resolved.F03` | 2.90 | 1,979,416,576 | 1.843 |
| `S4Homes.R1.Resolved.F04` | 5.40 | 2,892,709,888 | 2.694 |
| `S4Homes.R1.Resolved.F05` | 3.55 | 2,224,259,072 | 2.072 |
| `S4Homes.R1.Resolved.F06` | 1.69 | 1,672,609,792 | 1.558 |
| `S4Homes.R1.Resolved.F07` | 11.34 | 4,770,725,888 | 4.443 |
| `S4Homes.R1.Resolved.F08` | 10.84 | 4,682,743,808 | 4.361 |
| `S4Homes.R1.Resolved.F09` | 21.63 | 7,953,072,128 | 7.407 |
| `S4Homes.R1.Resolved.F10` | 1.91 | 1,648,443,392 | 1.535 |
| `S4Homes.R1.Resolved.F11` | 3.65 | 2,183,954,432 | 2.034 |
| `S4Homes.R1.Resolved.F12` | 52.80 | 17,396,957,184 | 16.202 |
| `S4Homes.R1.Resolved.F13` | 5.63 | 2,933,850,112 | 2.732 |
| `S4Homes.R1.Resolved.F14` | 37.19 | 12,337,954,816 | 11.491 |
| `S4Homes.R1.Resolved.F15` | 8.69 | 3,869,442,048 | 3.604 |
| `S4Homes.R1.Resolved.F16` | 22.16 | 7,695,368,192 | 7.167 |
| `S4Homes.R1.Resolved.F17` | 3.67 | 1,893,318,656 | 1.763 |
| `S4Homes.R1.ResolvedSupport` | 4.83 | 2,001,780,736 | 1.864 |
| `S4Homes.R1.Snapshots` | 0.83 | 1,399,406,592 | 1.303 |

[observed] Sum of these final successful build measurements: 1556.45 seconds; this excludes failed diagnostics, initial/repeated builds, export execution, default S3 build and checks.

[observed] Final repository check rerun passed in 4.56 seconds. All 116 retained sources also pass separate whitespace, cap, admission-token, LLP-anchor and measured-build assertions; tracked-file diff is empty.

[observed] **End (`date -u`): `2026-10-25T22:57:11Z`.** All R1 goals are closed. Remaining handoff is the orchestrator's requested import and one-line replacement; no interface change, proof sub-row, or open estimate remains. The two-hour proving stop was not reached.
