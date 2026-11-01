# Slice C: checked flow replay

[observed] Work started at **2026-11-01 17:01:39 UTC**, from `date -u`.
The frozen statement is `Layout.Dscan.StepSlice .flow`; the export is
`Layout.Dscan.SliceC.proof` in `Proof.lean`. Its premises are exactly those
in the frozen definition, including `AdapterSlice` and `AccessPolicy`.

[observed] The first successful build finished before **17:13:17 UTC**.
The theorem printed precisely the standard axioms `propext`,
`Classical.choice`, and `Quot.sound`.

## Context and scope

[observed] Read `validator-layout/SPLIT.md` in full, then the frozen
`Checker.lean`, `Relation.lean`, `Slices.lean`, and `Assembly.lean`, in that
order. Applied the local `llp-orient` and `style` skills. Foundation is
empty; the root and relevant current LLPs remain Draft.

[observed] The governing references are
[LLP 0002.003 §3.1](../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
and the implemented dscan evidence in
[LLP 0002.003.001 §7.14](../../../../llp/0002.003.001-s4-search-record.research.md#714-the-direct-scan-image-proved).
The change introduces no specification or process requirement. No existing
file is edited. The requested notes and proof files all live in `SliceC/`.

## Proof route and reusable lemmas

[observed] `Coordinates.lean` extracts partition and size facts from the
holes-aware checker. `leader_bound`, `edge`, `target_edge`, and `fall_edge`
construct bounded `CodeRel` witnesses directly. `code_at` supplies actual
code-bitmap membership from target entry placement and a bounded word index.
`code_rel_inside` retains the old image's concrete nonwrapping coordinate.

[observed] `Semantics.lean` proves that every flow instruction changes only
the PC, preserves the exact typing environment, has no data accesses, and
satisfies `ReservedInstruction`. `flow_last` uses the checked block body to
exclude flow instructions from its interior. `advance_path` restores every
field of the frozen `Related` relation, including ghosts and all vector bits.
The old execution's completion contract excludes a terminal cut at a checked
internal edge.

[observed] `Control.lean` extracts matching instructions from the local
word checker. `matching_execution` uses equal NZCV or typed equal register
reads to select the same Boolean successor in old and new states.
`Complement.lean` uses the pilot's `Paths.complemented_targets`,
`complemented_compare`, and `complemented_test`, with explicit bounded
swapped edges. The files reuse the pilot partition, fetch, coordinate,
register-read, and `jumpTo_decoded` lemmas through their narrow imports.

[observed] `Proof.lean` consumes B's frozen extraction and handles all four
edits. Deletion emits `[]`; unchanged and complemented flow emit one
instruction; inserted flow emits one taken instruction or the condition
followed by its checked administrative `B`. Both instructions have decode,
safe-access, code-PC, and reserved-register evidence on the same segment.

[observed] No `sorry`, `native_decide`, or `bv_decide` appears in these
sources. No agents, network access, remote commands, clone, stash, commit,
or repository-wide check was used. No open goal or statement disagreement
remains. LLP handoff: none; the orchestrator can record the completed slice
when assembling the other lanes.

## Verification

[observed] All Lean commands run inside `validator-layout/`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, under the requested `lean-guard.py`,
using `lake --offline env lean -M 30000 -j 1`. Builds are serial, and only
the five new modules are compiled. Logs use `raw/C-*.log`.

[observed] Final clean build: **5/5 modules passed, zero warnings**, about
**16 seconds** of combined compiler time, maximum reported process RSS
**3.04 GB**. Logs: `raw/C-final-Coordinates.log`,
`raw/C-final-Semantics.log`, `raw/C-final-Control.log`,
`raw/C-final-Complement.log`, and `raw/C-final-Proof.log`. The final
axiom report is exactly `[propext, Classical.choice, Quot.sound]`.

[observed] All four frozen statement-module SHA-256 hashes still match
`SPLIT.md`. The new files pass whitespace and 1,500-line checks; all new
Lean sources are free of the forbidden proof tactics. Git reports only
the new `validator-layout/Layout/Dscan/SliceC/` directory.

[observed] Finished at **2026-11-01 17:15:19 UTC**.
Total elapsed lane time: **13 minutes 40 seconds**.
No open goals remain; no commit was made.
