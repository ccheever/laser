# [observed] Lane P: small-offset word proof

[observed] 2026-10-31, worktree `sc-lz4w-P`. Started at 10:15 UTC.
Worked alone; no agent, network, remote command, clone, stash, or commit.
The real Git index is not staged. All source edits are under `Lz4W/Paths/`
plus the `Lz4W.lean` umbrella import.

[observed] Closed, with exactly the frozen type and no added hypotheses:

```lean
Lz4W.Paths.P.matchSmallCopy : Lz4W.Split.MatchSmallCopy
```

[observed] `PSlice.lean` supplies the theorem; `P.lean` is the umbrella.
It covers both match-copy PCs, the generic capacity guards, offsets 8–15,
the repeated patterns for offsets 1/2/4, the sequential seed for 3/5/6/7,
both unbounded copy loops, and the token/refusal rejoin. The remaining answer,
abstract transitions, safety, frames, ABI, and shared credit are proved.
There is no open goal and no counterexample to P's frozen statement was found.

[observed] `PAxioms.lean` audits all 160 public local definitions and theorems.
The audit contains only `propext`, `Classical.choice`, and `Quot.sound`.
The main theorem depends on exactly those three standard axioms.
There are no admitted proofs, custom axioms, or executable proof shortcuts.
Every new Lean file is below 1,500 lines; the longest has 180 lines.

[observed] Reusable helpers, all in namespace `Lz4W.Paths.P`:

- [observed] `PPeriodic.lean`: `modelByte`, `Prefix`, `prefix_zero`,
  `prefix_bytes`, `prefix_mono`, `prefix_store`, `modelByte_distance`,
  `prefix_transfer`, `prefix_transfer_eight`, and `prefix_transfer_original`.
  Transfers require the complete load to be initialized before its store.
- [observed] `PTransfer.lean`: `scalar_transfer_memory`,
  `scalar_post_transfer_memory`, `q_post_transfer_memory`,
  `scalar_post_prefix`, and `q_post_prefix` connect actual ISA transfers
  to that byte model. The Q helper permits every modeled vector register.
- [observed] `PSeed.lean` and `PBuilders.lean`: `seed_prefix`,
  `seed_read_phase`, `seed_next_eight`, and `seed_machine` establish every
  seed byte and the original match phase. The adjusted distances are the
  frozen 9/10/12/14, not a new periodicity assumption.
- [observed] `PPattern.lean`: symbolic 1/2/4 pattern bit and byte facts,
  including `insert_halves`, with no initialized-vector premise.
- [observed] `PWords.lean`: `segment_execWords` composes a finite word trace
  into an actual safe run; every listed instruction is checked against Image.
- [observed] `PLoops.lean` and `PRepeat.lean`: `copy8_loop` and
  `repeat16_loop` supply actual instruction bounds and safety for arbitrary
  match lengths. `PFinish.lean` supplies `match_done`, which restores the frozen invariant and credit.

[inferred] The periodic and ISA transfer helpers can be hoisted for W/T by
the orchestrator. This slice imports no other lane's path theorem and makes
no assumption about its implementation. No shared `Machine/` file was edited.

[observed] Orientation used the repository rules and scope fence,
[LLP 0000](../../../llp/0000-fire.explainer.md), the empty foundation and
current overlay, and [LLP 0002.003.003 §§2–3](../../../llp/0002.003.003-decompressor-record.research.md).
The frozen image, strict abstract/specification boundary, and existing shared
invariant govern this proof. [inferred] No LLP update or directional review
is needed for this proof-only change; hand-off is to the integrating lane.

[observed] Required validation commands, run inside `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/P-umbrella.log lake build Lz4W.Paths.P
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/P-full.log lake build Lz4W
python3 check_image.py
```

[observed] Results: umbrella PASS (491 jobs, 70.4 seconds, peak 3.65 GB,
including the rebuilt symbolic pattern proofs and all 160 audit entries);
full `Lz4W` PASS (0.5 seconds, peak 0.59 GB). Image PASS: 250 words,
1,000 bytes, SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
All four frozen-source hashes match SPLIT.md's review revision.

[observed] Repository validation uses the exact root-scoped isolated-index
adapter and setup in [SPLIT.md](../../SPLIT.md#reproduction), with package-local
`raw/check-index`, `raw/check-objects`, and `raw/check-bin/git`. The gate command
from the repository root is:

```sh
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/P-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] Repository gate PASS in 5.59 seconds: all budgets, 22/22 caps
regressions, issue formatting, and LLP metadata/references; zero errors and
zero unchecked references. Worktree and isolated staged whitespace checks PASS.
The real-index SHA-256 matches its pre-check baseline.

[observed] Finished at 10:56 UTC; elapsed work approximately 41 minutes.
No work remains open in slice P. No commit was made.
