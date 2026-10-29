# Shaped lexer memory row

[observed] The lane closes `SShape.Split.Memory.proof : SShape.Split.MemoryRow` in `Proof.lean`. The independent `Axioms.lean` invocation prints exactly `propext`, `Classical.choice`, and `Quot.sound`. Sources: `raw/memory/build-standard-Proof.log` and final verification logs listed below.

[observed] The theorem retains the frozen quantification over every actual `SShape.Run`. It proves `Endpoint.OutputMemory` for the complete caller token capacity and all 240 refusal bytes, including untouched suffixes and initialized ghosts. `Rows.lean` remains SHA-256 `e38833587d194706980299719fb4660667b017a0d4187e7f14b04bde6e7fdb51`; the shaped bytes remain SHA-256 `19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480` (`raw/shape/shaped.bin`, 6,105 words / 4,359 code words).

[observed] All new deliverable files are inside `validator-shape/SShape/Split/Memory/`. No existing tracked file was changed; no file was staged and no commit was made. Ignored proposals, diagnostics, and verification receipts are under `validator-shape/raw/memory/`. No other shape row directory is imported. Prior `SClean` and `STune` proofs are imported as authorized.

## Proof and decisions

[inferred] The invariant combines equality of ordinary bytes and ghosts outside saved-link slots, equality of pool bytes, a separate origin relation for the live LR and initialized saved LR words, reserved bases/SP, mapped PCs, and equality of registers demanded at the next memory-relevant boundary. It never requires equality of relocated saved-link payloads or discards initialization.

[observed] `SourceTrace`, `Precedent`, and `SourceFront` recover the preceding tuned proof's cursor at the *actual* admitted tuned prefix. This supplies real footprints for ordinary loads/stores and for the shortened newline loop's guarded byte read. It is not a proposed trace substituted for the run (`source_front`, `SourceFront.ordinary`, `Newline.source_byte_domain`).

[inferred] I chose a fresh conservative interprocedural demand proposal: real calls enter callees; returns include all 21 actual call continuations; whole changed regions are atomic boundaries. `demand.py` proposes it, and 70 small kernel-checked chunks plus 70 boundary/call chunks check all 4,419 sites. The certificate is untrusted. Regenerating it converges in three iterations and preserves SHA-256 `066380698b88cc4b4395e1805fd674bd0ef720ef3cdb67b3456f3a259eb1613d` (`raw/memory/demand-reproducible.log`).

[inferred] I proved each pure CFG for **all 64-bit operands**, using nine unsigned intervals, rather than adding a byte-range premise. The only nonarithmetic classifier identity has a kernel-checked 256-byte proof and a separate high-value argument. Literal source/target code and candidate paths are pinned to the actual certificate, then control, output, register framing, byte/ghost framing, and the exact projected emissions are proved on arbitrary states (`MacroData.pin0`–`pin3`, `MacroData.verified0`–`verified3`, `MacroData.step`). This connects the finite classifier reasoning to actual states without relying on isolated sample executions.

[observed] `NewlineCases`, `NewlineReads`, and `NewlineStep` prove all three actual 15→8-word loop paths: exhausted guard, newline byte, and advancing cursor. The target descriptor and byte values are justified by retained private descriptor storage and the actual source footprint. `Segments` consumes these proved prefixes from the actual returning trace; `Path.execute_memory` inducts on its remaining length and follows the frozen target projection.

[inferred] These invariant, demand, all-64-bit classifier, and whole-region induction choices are local proof choices. They add no premise to the row and make no directional language/image change. The local `Audit.lean` extends the existing package audit to the closed memory row; it changes no repository process or existing audit file.

## Attempts and guard use

[observed] Initial complete region/trace proofs elaborated, but their axiom print exposed auxiliary native-check axioms from Lean's default bitvector SAT tactic. Those proofs were rejected. A direct kernel SAT-certificate reduction then exhausted Lean's allocation budget: exit 1, 89.6 s, guard peak 31.46 GB (`raw/memory/build-KernelMacro00.log`). I abandoned that formulation and replaced every such invocation with the arithmetic/finite-kernel proofs described above. The final sources contain no SAT tactic invocation, added axiom, admission, or native decision command; the theorem and declaration audits check the actual closure.

[observed] Every Lean/Lake invocation was launched through `/Users/ccheever/projects/laser-lanes/_orch/lean-guard.py`; its limit was never raised. One early diagnostic overlap violated the one-guard-at-a-time rule: I interrupted the second guard, and its child completed after the guard stopped. That invocation is not used as verification evidence. All final sources and the required handoff commands were subsequently run under uninterrupted, serialized guards. No `.lake` deletion or `lake clean` occurred.

## Reproduction and final verification

[observed] From `validator-shape`, first run `python3 SShape/Split/Memory/demand.py` if the ignored demand proposal is absent. Import `SShape.Split.Memory.Proof` for the closed row. No change to `Assembly.lean` is needed in this lane.

[observed] Every command in the final table was guarded, with `LAKE_JOBS=1` and `LEAN_NUM_THREADS=1`. Complete exact argv, cwd, UTC times, exit codes, elapsed seconds, source hashes, and peak RSS are in `raw/memory/final/receipt.json` and `required-receipt.json`. Each invocation also has a `.log` and `.resource.txt` there. The serialized drivers are `raw/memory/final-verify.py` and `required-verify.py`.

| Check | Guarded command | Result |
|---|---|---|
| 60 individual fresh source checks | `lake env lean -M 30000 SShape/Split/Memory/<file>.lean` | 60/60 passed; exact commands and hashes in `receipt.json` |
| Closed headline build | `lake build SShape.Split.Memory.Proof` | Passed; only the three standard axioms (`build-standard-Proof.log`) |
| Memory audit build | `lake build SShape.Split.Memory.Audit` | Passed; 1,700 owned declarations / 1,397 theorems; 0 admissions, no added axioms or overrides |
| Package build | `lake build` | Passed |
| Independent axiom print | `lake env lean -M 30000 SShape/Split/Memory/Axioms.lean` | Passed; exactly `propext`, `Classical.choice`, `Quot.sound` |
| Fresh package audit | `lake env lean -M 30000 SShape/Audit.lean` | Passed; 1,194 declarations / 947 theorems, 86 sources; 0 admissions, no added axioms or overrides |
| Repository check (repo root) | `npm run check` | Passed; 7 cap categories, 22/22 cap regressions, issue format, 130 LLP docs / 7,682 references; 0 errors / unchecked |
| Tracked whitespace (repo root) | `git diff --check` | Passed; no tracked diff |

[observed] `npm run check` and `git diff --check` inspect tracked changes. Per the lane prohibition on staging, the new files remain untracked. An additional direct source check covers all 60 owned Lean files: directory/import fence, required LLP references, whitespace, no banned declaration/proof command, and the 1,500-line cap; maximum file length is 336 lines (`raw/memory/owned-source-check.log`). The orchestrator must rerun the tracked-file checks after adding these files.

[observed] The heaviest **fresh module check** was `Audit.lean`: **4.11 GB peak RSS**, 30.7 s (`raw/memory/final/Audit.resource.txt`). The largest successful development build measured 4.50 GB; the rejected kernel-SAT attempt measured 31.46 GB. All values use the unchanged guard's decimal-GB RSS measurement.

[observed] UTC milestones were recorded with `date -u`; the complete lane elapsed **1 h 38 m 15 s**. M1 records the implementation milestone before the axiom-print rejection; it is not standard-axiom verification evidence. Source: `raw/memory/milestones.txt`.

| Milestone | UTC, 2026-10-29 | Time since preceding milestone |
|---|---|---|
| Start | 20:10:56 | — |
| M0: entry, links, source-provenance scaffold | 20:18:37 | 7 m 41 s |
| M1: first complete region transitions; subsequently rejected native auxiliaries | 21:06:48 | 48 m 11 s |
| M2: closed headline with standard axioms | 21:41:11 | 34 m 23 s |
| M3: 60/60 fresh source checks | 21:47:47 | 6 m 36 s |
| M4: all required handoff commands passed | 21:48:35 | 0 m 48 s |
| End: report and scope/hash review | 21:49:11 | 0 m 36 s |

## Files created

[observed] There are 60 Lean modules, `demand.py`, and this report. The following inventory covers every Lean module; all paths are relative to this directory.

| Purpose | Lean files |
|---|---|
| Memory, link, and machine invariant | `State.lean`, `Bytes.lean`, `Links.lean`, `LinkMemory.lean`, `Live.lean`, `Machine.lean`, `PC.lean` |
| Actual source and prefix adapters | `SourceTrace.lean`, `Trace.lean`, `Precedent.lean`, `SourceFront.lean`, `Prefix.lean` |
| Checked demand and boundary proposals | `Demand.lean`, `DemandExtra.lean`, `DemandSound.lean`, `Finite0.lean`, `Finite1.lean`, `Finite2.lean`, `Finite3.lean`, `Finite4.lean`, `FiniteFacts.lean`, `CallFinite0.lean`, `CallFinite1.lean`, `CallFinite2.lean`, `CallFinite3.lean`, `CallFinite4.lean`, `CallFacts.lean` |
| Ordinary instruction preservation | `MemoryOperands.lean`, `MemoryStatic.lean`, `MemoryRules.lean`, `SavedRules.lean`, `ScalarRules.lean`, `ControlData.lean`, `ADR.lean`, `StepData.lean`, `Flow.lean`, `Conditional.lean`, `Normal.lean` |
| Actual classifier CFGs | `Classifiers.lean`, `MacroData.lean`, `MacroPins.lean`, `RegionFrame.lean`, `MacroSound.lean`, `Macro00.lean`, `Macro0Cases.lean`, `Macro1Cases.lean`, `Macro2Cases.lean`, `Macro3Cases.lean`, `MacroCases.lean`, `MacroStep.lean` |
| Guarded newline loop | `NewlineData.lean`, `NewlineCases.lean`, `NewlineSound.lean`, `NewlineReads.lean`, `NewlineStep.lean` |
| Composition, headline, and audits | `Segments.lean`, `Path.lean`, `Proof.lean`, `Axioms.lean`, `Audit.lean` |

[observed] Existing files changed: none. Removed diagnostic sources were moved into ignored `raw/memory/` and are not deliverables.

[observed] Done: the exact closed row, actual-state macro/newline connections, complete output/ghost framing, code-origin LR payload relation, standard-axiom and source/override audits, and every requested handoff check. No theorem obstacle remains.

[inferred] Remaining lane estimate: **0 hours**. Combining this row with the independently proved control, safety, and values rows and committing belongs to the orchestrator. No held-out inputs or performance tuning were used.
