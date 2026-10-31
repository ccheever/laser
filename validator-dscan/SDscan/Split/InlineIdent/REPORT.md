# InlineIdent lane report

[observed] **Incomplete.** `SDscan.Split.InlineIdent.proof : SDscan.Split.InlineIdentRow` was not constructed. There is no kernel-checked refutation. The requested theorem is absent; the final requested axiom check exits 1 with `Unknown constant SDscan.Split.InlineIdent.proof`.

[observed] First recorded UTC time: **2026-10-31T00:41:22Z**. The milestone file was opened at 00:42:40Z. Deadline: **2026-10-31T07:41Z**. Final end time is recorded below after the last audit.

[observed] All source additions are under this directory. No tracked source file outside it was changed. No commit, agent, network access, clone, remote command, or stash was used. The actual Git index was left unchanged; repository checks used an isolated index and object directory under `raw/inline-ident/` to include the new files.

## Closed results

[observed] `Checkpoint.lean` imports every retained proof module. `Audit.lean` prints axioms for the principal closed results. These audits contain only subsets of `propext`, `Classical.choice`, and `Quot.sound`.

- [observed] `Scan.lean`, `Sentinel.lean`, and the locally proved `Helper/` modules establish actual finite NEON scan paths: two overlapping unaligned Q loads, the classifier and mask, hyphen lookahead, LF sentinel, progress by 16, limit clamp, safety, reserved-register preservation, and physical fetching. Inline entry/continuation are 3360/3446; helper entry/continuation are 1832/1889.
- [observed] `Scalar/` and `ScalarHelper/` prove complete scalar least-boundary scans, including real spill/reload and bounded-byte-call paths. Constructed source scans are proved to be prefixes of the actual returning shaped execution, and obtain their safety from that same execution.
- [observed] `Origins/Prefix.lean` proves `origin_actual_prefix`. The checked origin interpreter covers actual original shaped prefixes, not hypothetical target completions. `Origins/AtInline.lean` derives the real cursor/limit bounds and source/length descriptors. `Replay/DescriptorRead.lean` derives descriptor initialization from the actual source load.
- [observed] `Replay/InlineStep.lean` proves **`inline_replay_step`**. From an actual shaped prefix plus the incoming replay register/memory relations, it constructs the complete local replacement, safe fetched target words, continuation context, live-register equality, retained memory and initialization equality, and preserved runtime placement. It includes equal and reversed bounds. **Its incoming replay relations are still obligations of the unfinished global induction.**
- [observed] `Replay/Helper/Step.lean` and `Replay/Helper/ShadowStep.lean` close the corresponding local helper steps for the two replay images. They are proved locally; no other SDscan row directory is imported.
- [observed] `Replay/Shadow*.lean` construct the total unchanged inline scalar shadow, its live-register and memory frames, actual source-image fetches, and its initial relation/runtime. `Replay/Observation.lean` proves uniqueness against the supplied source completion for a fetched returning shadow path.
- [observed] `Replay/MemoryStep.lean` and `Replay/PureStep.lean` prove complete ordinary memory and pure steps for image 2. Supporting modules prove ordinary load footprints, actual access-permission transfer, fresh full-word home initialization, call-context successor transport, PC agreement, control/BL/ADR value transport, and exit register demands.
- [observed] The finite certificates check 4,938 origin nodes and 4,669 replay nodes, including their correspondence. Quoted JSON inputs are retained under `Data/`; proposal generation is untrusted and its facts are independently kernel-checked.

## Exact remaining obligation

[observed] There is no whole-program replay theorem assembling these local results into a returning path. No `MachineCompletion (after 1) ... run.observation` has been derived.

[inferred] The remaining implementation is:

1. Generalize or instantiate the ordinary fetched/runtime step adapters for the image-1 shadow. The value, access, initialization, and PC lemmas are image-independent; the existing packaged memory/pure steps name image 2.
2. Induct over the actual original `SShape.Run.shaped` trace, maintaining the mapped origin context, actual source prefix, target code prefix/runtime, live GP/flags, retained bytes, demanded private homes and initialized ghosts. Consume whole scalar segments at both macro entries. Build both the image-1 shadow and image-2 target paths. Initial relations, ordinary source successor/context transport, and local macro continuations are closed.
3. At the returning boundary, derive observation and ABI equality, use the image-1 returning-shadow uniqueness lemma to identify `run.observation`, and apply `Word.completion_of_path` to **one complete image-2 path, fuel, and final state**.

[inferred] This is unfinished proof assembly, not evidence that the frozen row is false. Remaining estimate: **3–6 additional hours**, excluding review and cold upstream rebuilds. The estimate is uncertain because the coupled induction and endpoint monitor assembly have not yet been checked.

## Wall-clock milestones

[observed] Times below are UTC on 2026-10-31. Durations are wall time since the preceding row; the first uses 00:41:22Z. Detailed timestamps and intermediate checks are in `raw/inline-ident/milestones.txt`.

| Milestone | UTC | Duration | Result |
|---|---|---|---|
| M1 | 00:48:31 | 7m 09s | Classifier and boundary lemmas |
| M2 | 00:56:18 | 7m 47s | Loads, hit clamp, reserved frame, padding |
| M3 | 01:05:10 | 8m 52s | Terminating safe NEON loop and fetch bridge |
| M4 | 01:10:10 | 5m | Complete local inline scan |
| M5 | 01:21:22 | 11m 12s | Frame parity and tuned store provenance |
| M6 | 01:37:07 | 15m 45s | Shaped store provenance and replay liveness checks |
| M7 | 03:56:13 | 2h 19m 06s | Scalar lookahead, helper NEON summary, origin checks |
| M8 | 04:29:21 | 33m 08s | Revised origin certificate and incoming requirements |
| M9 | 04:56:48 | 27m 27s | Actual origin register/control and home transfers |
| M10 | 05:28:08 | 31m 20s | Universal actual shaped-prefix interpretation |
| M11 | 05:42:14 | 14m 06s | Complete scalar inline scan and actual suffix |
| M12 | 06:00:33 | 18m 19s | Local paired scan and helper scalar context |
| M13 | 06:14:31 | 13m 58s | Inline continuation GP and demanded-memory transport |
| M14 | 06:25:06 | 10m 35s | Total inline pair with derived entry premises |
| M15 | 06:30:20 | 5m 14s | Full local inline replay step |
| M16 | 07:09:32 | 39m 12s | Ordinary steps, read footprints, fresh homes, context edges |
| M17 | 07:35:05 | 25m 33s | Source-image shadow, exit facts, final auxiliary audits/checks |

[observed] A context-free liveness experiment was rejected: it made 18 dirty inline homes live. The retained certificate uses checked call contexts. An earlier monolithic scalar lookahead normalization failed and was replaced with smaller opaque stages.

## Memory

[observed] Every lake/Lean command used the supplied guard, one at a time, with one job/thread and the unchanged 32 GB limit. No `MEMORY STOP` occurred. Maximum observed guard RSS was **23.67 GB** during an unsuccessful monolithic scalar lookahead attempt. The heaviest successful final module was **`Replay/RootByteCheck.lean`**: the guarded root-byte/hardware-live build peaked at **9.28 GB**, 20.7 s (`raw/inline-ident/replay-root-and-live-02.log`; RSS was reported by the guard on stdout). The self-contained origin-data rebuild took 730.5 s and peaked at 6.53 GB. No upstream package rebuild was requested.

## Final validation

[observed] All commands below ran through the supplied guard. Log paths are relative to `validator-dscan/`.

| Check | Result | Log |
|---|---|---|
| All retained modules and auxiliary audit | Pass, 5.1 s, 3.07 GB | `raw/inline-ident/final-checkpoint-02.log` |
| `lake build` | Pass, 2.2 s, 0.20 GB | `raw/inline-ident/final-lake-build.log` |
| `lake env lean -M 30000` printing requested theorem axioms | **Fail: requested constant absent**, 1.6 s, 3.02 GB | `raw/inline-ident/final-requested-axioms.log` |
| `lake env lean -M 30000 .../Audit.lean` | Pass, standard axioms only, 1.7 s, 3.04 GB | `raw/inline-ident/final-auxiliary-axioms.log` |
| `npm run check` | Pass, 5.0 s | `raw/inline-ident/final-npm-check.log` |
| `git diff --check` | Pass | `raw/inline-ident/final-diff-check.log` |
| `git diff --cached --check` with isolated index | Pass | `raw/inline-ident/final-cached-diff-check.log` |

[observed] The temporary failing requested-axiom input was removed from the source tree after execution; its exact text is saved in `raw/inline-ident/requested-axioms-input.txt`. No retained Lean module contains `sorry`, an added axiom, `native_decide`, or debugging `trace_state`.

[observed] Frozen hashes remain:

- `Rows.lean`: `8b6f6707c5cb7f0e61019862733197f966cb9407b51af099e8d28cc5f75dce9a`
- `Assembly.lean`: `8e37017311f88c980d4ed9233b118ad53a4b5cf92722331f3d99e7c3e37f9189`

[observed] Post-report checks also passed with the report included: `report-npm-check.log`, `report-diff-check.log`, and `report-cached-diff-check.log` under `raw/inline-ident/`. A log scan found no built module outside this lane namespace. Final scope review found no retained module missing from `Checkpoint.lean` and no forbidden declarations or debugging residue.

[observed] **End: 2026-10-31T07:41:02Z.** Elapsed since the first recorded date: 6h 59m 40s. The deadline was reached with the universal transfer row unproved. No proof work continues beyond this handoff.
