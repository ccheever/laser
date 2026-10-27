# Layout proof pilot

**Status:** Partial proof pilot; no proved layout image
**Author:** Codex, lane sc-layoutpf
**Date:** 2026-10-27 UTC

[observed] The structural word checker accepts the exact all-function V2
layout: **1,072 blocks, 8,246 → 8,115 code words**, 155 deleted jumps,
24 inserted jumps, 126 complemented conditions, 767 unchanged terminators,
and **312 identical literal/padding bytes**. The generic semantic soundness
theorem is **not proved**. No `Refines lexerS3 v2LayoutImage.toArtifact`
theorem or deployment receipt was produced.

[inferred] **Revised incremental forecast: 12–35 additional lane-hours for
the generic layer plus a route-(b) instance**, under the current S3/S4 image
discipline. This is a forecast with explicit unmeasured multipliers below,
not a measured completion price or a budget authorization. Address-use
invariants, rather than Boolean condition complementation, dominate the
remaining work. The pilot does not justify calling the borrowed 10–26 h
floor a reliable cap.

## Governing context and boundary

[observed] Read `CLAUDE.md`, `rules/RULES.md`, `rules/NOT-DOING.md`, the
root LLP, the foundation/current links, and the `llp-orient` and `style`
skills. Foundation is empty. Governing references are
[LLP 0002.003 §3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers), and
[§11.8](../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
The authorized pilot is decision 22 in
[LLP 0002.003.001 §7.5](../llp/0002.003.001-s4-search-record.research.md#75-layout-on-the-priced-route-and-on-v2).
No LLP promotion, design change, or skill handoff was made.

[inferred] The assignment and choices here are orchestrator/lane instructions,
not statements confirmed by ccheever. This package prices a postpass; it does
not authorize or finish the full layer. Existing validator sources, frozen
S2 IR, deployed images, and original experimental products are unchanged.
No subagent, remote command, held-out tuning, staging, or commit was used.

## What the checker actually checks

[observed] `Layout.Certificate` records old/new code extents, entry word
indices, old blocks and their new starts, each terminator edit, physical
block order, and an untrusted inverse order. `Layout.permutation` checks both
inverse directions. `Layout.partitions` checks a complete old partition and
a complete new partition, including zero-length blocks formed by deleting
a block consisting solely of `b`.

[observed] `Layout.check` decodes both word arrays with the existing
`Validator.Arm64.decode`. It checks every body instruction, branch target,
fallthrough, inserted/deleted jump, complement, call target and continuation,
and the complete unchanged suffix. Ordinary instructions must retain their
exact word. ADR and literal loads may target only the suffix; literal loads
must fit completely inside it. Branch targets must be old block leaders and
map to the new targets. Only ordinary condition codes 0–13 may be complemented;
AL/NV are explicitly excluded. CBZ/CBNZ and TBZ/TBNZ retain operands and
reverse only their tests. Indirect jumps other than `ret x30`, ADRP, and
ADR into code are rejected.

[observed] `Layout.artifact` constructs entry, bitmap and relocated pool
metadata; `Layout.checkArtifact` checks the supplied metadata against that
construction. This closes an easy interface hole: checking arrays alone
cannot establish facts about an independently supplied bitmap or entry.
**Declaration-specific pool alignment is still unchecked.** Neither
`check` nor `checkArtifact` is advertised as semantically sound.

[observed] The V2 producer in `check_v2.py` uses the retained
`experiments/raw/layout2/v2-copy-trace-layout.{s,o}` and V2 block map from
the `layout v2-copy --all-functions` experiment described in
[LAYOUT2.md](../showcase/lexer/arm-d/experiments/LAYOUT2.md#construction-and-checks-before-timing).
It rechecks the original object against the deployed word manifest. The
layout assembly was also reassembled during this pilot and its complete
text compared with the retained object:

| Image | Bytes | SHA-256 of complete text |
|---|---:|---|
| Old V2 | 33,296 | `f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf` |
| Layout V2 | 32,772 | `50c82079ad947d85574d3f3f1d641c6a35517bb488b64019ef0df24ba87c0f59` |

[observed] Generated arrays/certificates and logs are under `raw/layoutpf/`,
outside the package build. `#eval` reports `(true, true)` for partitioning
and the complete checker, and `[]` for failing blocks. No profile weights,
test-input behavior, or held-out contents enter the checker.

## Exact proved boundary

[observed] The closest composition theorem is
**`Layout.Composition.refines_of_transfer`**:

```lean
theorem refines_of_transfer (p : Program) (old new : Artifact)
    (proved : Refines p old) (transfer : Transfer p old new) :
    Refines p new
```

[observed] `Transfer` is a **semantic proof obligation**, not the structural
checker disguised as a proof. Its fields require new compatibility/coverage
and a pairing for every new entry. Each pair supplies a valid old entry,
transports source execution/observation/safety, and transports complete
machine execution with every safety/ABI conjunct. Constructing it from the
accepted certificate is the missing theorem.

[observed] `Layout.v2_refines_of_transfer` applies that theorem to the exact
`S4V2R.V2.lexer_shape_recipe_refines` and `shapeRecipeImage.toArtifact`.
It still has the explicit `Transfer` premise. The generated
`Layout.V2Check.old_words_bound` separately kernel-binds the producer's
old array to `S4V2R.V2.shapeRecipeImage.words` using its existing literal
theorem. This is word binding, not a new V2 refinement instance.

[inferred] The paired-completion interface is cleaner for composition than
requiring equal machine fuels or raw initial memories. Existing
`RefinesAt` already quantifies independent source/machine fuels. Layout
also changes the image extent, pools in `EntryInput`, placed code bytes,
initialized-byte ghosts, and saved snapshot. A same-`a`, same-`m`, same-fuel
transport would omit real obligations. `SourceResult` and `Completes` expose
these obligations while preserving the existing `Refines` conclusion exactly.

[observed] Additional proved exports:

| Lean names | Proved scope |
|---|---|
| `Layout.condition_complement`, `complemented_branch`, `complemented_compare`, `complemented_test` | All relevant tests, preserving the complete non-PC state, hence NZCV. |
| `Layout.Paths.ghost_step`, `deleted_jump`, `inserted_fallthrough`, `inserted_taken` | Actual ghost-augmented machine paths; the inserted jump costs two new steps on fallthrough and one on the taken arm; initialized bytes and entry snapshot survive. |
| `Layout.Paths.complemented_targets` | Arbitrary supplied successor relation across a complemented branch. |
| `Layout.CheckedControl.branchCond_sound` | The word check's accepted B.cond edit implies the relocated successor relation on the real `exec`, given decoded forms, matching flags and bounded PC coordinates. |
| `Layout.Simulation.simulate_run` | A one-old-step/zero-or-more-new-steps simulation lifts every finite old run to a finite new run. No equal-fuel requirement. |
| `Layout.MemoryRelation.read_eq`, `store_equal`, `saved_links_related`, `restored_links_related`, `pool_add`, `pool_read` | Public-byte agreement, equal stores, related private link values, translated pool offsets and equal pool loads. These are primitives, not a loop invariant. |
| `Layout.Composition.completion_unique`, `of_completions` | First-external-return monitors imply unique complete fuel/state, so one good completion supplies the existing universal ABI clause. |

[observed] `Layout.Tests` contains **14 kernel-checked regression theorems**,
including wrong targets, changed pools, duplicate block order, wrong entry,
wrong complements, AL/NV, all 16 NZCV cases, and unequal inserted-jump fuels.
`Layout.Obstructions` adds **six kernel-checked facts** about accepted edits
and their actual run results. `Layout.Audit` prints axioms for 35 selected
exports, including the generic composition and existing V2 headline:
only `propext`, `Classical.choice`, and `Quot.sound` occur.

[observed] **No file contains a proved theorem with an admission. No `sorry`,
added `axiom`, or `native_decide` was used.**
`scratch/Goal.lean`, outside all build targets, records
`Layout.Scratch.RequestedEndpoint`, `SufficientEndpoint`, and
`LocalSimulationEndpoint` as **uninhabited proposition definitions**.
There is no scratch theorem stated with `sorry`; those definitions provide
no proof and cannot discharge an obligation.

## Why the whole theorem is still open

[observed] `Validator/Arm64/Exec.lean` fetches instructions from the same
byte-addressed `mem` as data. Relative offsets become concrete 64-bit
additions to `s.pc`; `bl` stores `s.pc + 4` in x30, ADR adds `s.pc` (ADRP
uses its page), and literal loads read at `s.pc + off`. `ret` reads the
concrete register value. Re-encoding relative fields is therefore necessary
but does not by itself establish an execution simulation.

[observed] Two accepted structural edits demonstrate the missing address-use
discipline in `Layout.Obstructions`:

- `adr_old_result` / `adr_new_result`: both return normally to PC 256,
  but x0 changes **16 → 12** because it contains the moved pool address.
- `call_old_result` / `call_new_result`: both return to PC 256 and restore
  x30 to 256, but x0 changes **12 → 8** because the callee copies BL's link.

[inferred] These refute unrestricted raw-register/result preservation from
the structural checker. They do **not** claim to refute V2's refinement or
the fully quantified `Refines` implication: no source-level `Refines`
counterexample was constructed. They rule out the naive state relation
equating all registers and memory, and identify a restriction/invariant a
sound checker must establish. The private saved-link bytes may also differ
while the observable public data and ABI agree.

[observed] V2 has 29 calls, 18 save/restore slot pairs, one ADR and 18
functions (retained block map). The table-free route-(b) target has 892
blocks, 21 calls and one ADR, with the same style of x6-relative x30
save/restore pairs. These inventories are structural observations, not
proved noninterference or an instance of an as-yet-unavailable proved route-(b)
base. Existing byte lemmas in `Validator/Lower/FragmentV1/{Memory,Calls}.lean`
made the save/load primitives cheap; the missing work is their global use.

[inferred] Precise remaining obligations, without an implied choice of a
new production architecture:

1. Prove old/new partitions, inverse permutation, and coordinate-map range
   facts from the finite checker, including zero-sized new blocks.
2. Prove unchanged non-PC instructions preserve the chosen state relation.
3. Connect evolving image placement, decoder results and data-memory frames
   to actual fetch at every mapped PC, with 64-bit no-wrap facts.
4. Relate BL links and return continuations, including the inserted-B
   trampoline immediately after a moved call.
5. Track saved links in private frame slots and prevent ordinary loads,
   stores or arithmetic from treating those link bytes as public data.
6. Track the ADR-created pool pointer through moves, stores, reloads,
   arithmetic and loads; reject escapes that expose numeric addresses.
7. Define a finite address-use certificate/checker, and prove its instruction
   rules sound. Endpoint `Refines` supplies no ready-made per-PC invariant.
8. Compose block simulations across every cold/hot edge. The finite-run lift
   permits zero new steps; independent divergence reflection would need a
   rank/progress argument. Do not infer it from the current lift.
9. Transport all-prefix access safety, ghosts, fetched-PC validity, immutable
   regions, SP and reserved-register monitors through administrative steps.
10. Establish paired universal entries, compatible metadata, pool alignment,
    image placement, return-outside facts and nonvacuous coverage.
11. Prove source execution/observation/safety congruence when image memories,
    image extent and pool placements change. `SourceResult` currently exposes
    this premise; it does not prove it.
12. Close external-return correspondence and ABI transport with those facts.
13. Stage complete word/certificate kernel checks and the final axiom audit,
    then instantiate the actual proved route-(b) image once it exists.

[observed] Items 1–3 and 8–12 have supporting local lemmas, not full proofs.
The address-use checker and per-PC/global invariant in 4–7 are not started.
No V2 `Transfer` was constructed. M4's full refinement instance is skipped
because it depends on those missing semantic obligations.

## Measured time and revised price

[observed] Wall-clock intervals below include reading, edits, failed attempts
and compilation. They are elapsed lane time, not CPU time or a claim that
the full layer progresses at a constant lines/second rate. Exact launches,
statuses, times and ordinary-run RSS are retained in `raw/layoutpf/lean-runs.jsonl`;
the sequential final check has its own `verify-*/summary.json`.

| Part | UTC interval, 2026-10-27 | Measured hours |
|---|---|---:|
| Orientation, package, certificate, checker, first successful V2 evaluation (M1) | 18:09:07–18:16:15 | 0.119 |
| Generic finite-run lift and exact Refines composition structure (M2) | 18:16:15–18:18:59 | 0.046 |
| Obstruction proofs, metadata, fixtures, checked paths, conditional V2 wiring | 18:18:59–18:27:24 | 0.140 |
| Memory-relation primitives and checked B.cond semantic bridge | 18:27:24–18:32:18 | 0.082 |
| Sequential audit, V2 literal binding, permutation/reduction probes and report draft | 18:32:18–18:42:54 | 0.177 |
| Report finalization and repository gate | 18:42:54–18:48:02 | 0.085 |

[inferred] To make the forecast reproducible, use the **0.082 h measured
memory/checked-control slice as one planning unit** (about five minutes).
The remaining integrated obligations are harder than that slice, which
already reused existing memory lemmas. The following unit counts are
explicit judgment multipliers, not additional observed measurements:

| Remaining work | Estimated five-minute units | Additional hours |
|---|---:|---:|
| Partition/map facts, ordinary-step laws, evolving fetch (items 1–3) | 6–12 | 0.5–1.0 |
| Links/trampolines, private cells, pool-pointer discipline and its finite checker (4–7) | 60–180 | 5.0–15.0 |
| Trace closure, all-prefix monitors, paired entries, source congruence and ABI (8–12) | 44–132 | 3.7–11.0 |
| Kernel staging and generic audit (13, before the route instance) | 4–12 | 0.3–1.0 |
| **Generic layer remaining** | **114–336** | **9.5–28** |
| Route-(b) certificate, binding, integration, final audit | 24–72 | 2–6 |
| **Combined, rounded** | | **12–35** |

[inferred] This price assumes a validator restricted to the address-opaque
S3/S4 image patterns just inventoried, not arbitrary Arm64 programs.
The 4–7 band is the largest uncertainty: its global invariant and checker
were not measured to completion. An unrestricted layout theorem with equal
raw results is false; budgeting it as a longer version of the same proof
would be misleading. A failed first invariant could exceed the quoted upper
end. The measured pilot time is additional to this remaining-work forecast.

[inferred] Compared with the borrowed 10–26 h floor: condition/NZCV laws,
zero/multiple-step finite execution, exact Refines wiring and byte-level
save/load facts were easier than a new ISA proof. Concrete code pointers,
saved-link cells, moving literal addresses, ghost snapshots, universal
entries and source congruence add work absent from a block-graph argument.
The revised band therefore has a similar lower end and a wider upper end,
now tied to an obligation inventory and measured local proof rate. It
excludes proving route (b)'s earlier optimization passes, official timing,
and any claim that V2's or an unproved base's speedup transfers to new words.

## Verification and decisions

[observed] Verification commands and results are finalized at M5 below.
The important reproducible commands are:

```sh
python3 validator-layout/verify.py
python3 validator-layout/check_v2.py --out raw/layoutpf/V2Final.lean --bind
cd validator-layout
lake env lean -M 30000 ../raw/layoutpf/V2Final.lean
```

[observed] Use a fresh `--out` path: the producer refuses overwrites.
`verify.py` discovers Lake's environment offline, invokes one Lean child
at a time with `-M 30000 -j 1`, checks 13 local modules, and validates the
35 printed axiom reports. It samples its recorded child's RSS on macOS and
stops it at 38 GB or 120 seconds. It never invokes a dependency build.
The library's default target is `Layout.Audit`; scratch and generated V2
arrays are outside that target. No existing `.lake` was cleaned or deleted.

[observed] Two complete `decide +kernel` certificate probes were stopped at
their **120-second caps**. The second used the final explicit inverse-order
check; it printed the successful evaluation and old-word binding first. Its
recorded Lean PID 47132 reached **31,473,352,704 bytes RSS** in libproc
samples (`raw/layoutpf/kernel-memory.json`), below the 38-GB stop guard and
40-GB lane limit. The process group recorded at launch was terminated by
the timeout. This leaves a full certificate acceptance proof by kernel
reduction unfinished; evaluation acceptance is established. Staging the
check is part of the remaining instance price. No dependency was rebuilt.

[observed] A `lake --no-build build Layout.Audit` probe replayed warm
dependency logs and reported missing local Lake traces; it rebuilt nothing.
This pilot uses the sequential verifier rather than Lake's parallel build
scheduler. An initial `/usr/bin/time -l` wrapper could not read the sandboxed
system clock; `ps` was also unavailable. Later runs used Python timing,
`resource` and libproc sampling. These tool limitations did not change proofs.

[observed] Failed construction/proof attempts are retained in raw logs:
the first producer used a slow quadratic assembly search; early generated
structure indentation was invalid; ordinary `decide` could not reduce a
well-founded merge-sort permutation check; namespace/projection resolution
and a byte-index normalization needed corrections; a direct save/read
conversion hit Lean's heartbeat limit until the store equality and
128→64-bit truncation were proved separately. Final package checks pass.

[inferred] Choices beyond the brief: use word coordinates and an explicit
inverse order; preserve the entire suffix including padding; reject unsupported
address-taking/indirect-control forms; keep structural checking visibly separate
from semantic soundness; use paired complete executions and a semantic
`Transfer`; record open statements as proposition definitions instead of
admitted scratch theorems; retain concrete counterexamples; and use a sequential,
guarded local verifier with warm path dependencies. These are pilot choices,
not ratified production decisions. No existing process gate was added.

## Milestones and handoff

[observed] Start **2026-10-27T18:09:07Z**, hard stop **21:09:07Z**.
Milestone timestamps come from `date -u` and `raw/layoutpf/times.json`.
M1 and M2 are achieved; M3 records precise remaining obligations, M4 skips
the full V2 instance, and M5 records the completed report/gate.

[observed] Final milestone record:

| Milestone | UTC, 2026-10-27 | Result |
|---|---|---|

| start | 18:09:07Z | Pilot starts |
| M1 | 18:16:15Z | Certificate/checker accepted V2 by evaluation |
| M2 | 18:18:59Z | Exact composition interface and finite-run lift proved |
| M3 | 18:42:54Z | Local proofs complete; generic soundness obligations recorded |
| M4 | 18:42:54Z | Full V2 refinement skipped; old words bound and structural check accepted |
| M5 | 18:45:53Z | Report written; repository gate and explicit source checks pass |
| end | 18:48:02Z | Handoff; no commit or staging |

[observed] Total elapsed **38.92 minutes (0.649 lane-hours)**, within the three-hour maximum.

[observed] Final verification results:

| Command / family actually run | Result |
|---|---|
| `python3 validator-layout/verify.py` | **13/13 modules pass; 35 axiom reports; zero failures.** Final run `raw/layoutpf/verify-yxh6e96j/summary.json`; worst ordinary-module RSS 2.514 GB. All 20 fixture/obstruction theorems compile. |
| `python3 validator-layout/check_v2.py --out raw/layoutpf/V2Final.lean --bind`; `lake env lean -M 30000 ../raw/layoutpf/V2Final.lean` from the package | **Pass in 10.596 s**, RSS 2.539 GB: all 1,072 blocks accepted, no failing blocks, old-word binding has only allowed axioms. |
| Same generator with `--kernel`, followed by the guarded Lean invocation, twice | **Incomplete: both 120 s caps reached**, exit 124. The final inverse-order variant's sampled RSS peaked at 31.474 GB. No `checked` theorem is claimed. |
| `clang -c showcase/lexer/arm-d/experiments/raw/layout2/v2-copy-trace-layout.s -o raw/layoutpf/rebuilt-v2.o`, followed by object-text comparison | **Pass:** all 32,772 bytes and the full text SHA-256 match. |
| `lake --no-build build Layout.Audit` | Expected missing-local-trace failure, exit 3; warm dependencies replayed, nothing rebuilt. Superseded for verification by the sequential direct-Lean check. |
| Individual `lake env lean -M 30000 -o ... Layout/<module>.lean` development runs; `lake env lean -M 30000 scratch/Goal.lean` | Initial failures described above; every final package module and the scratch proposition file pass. Exact launches/statuses in the raw run log. |
| Explicit Python AST/JSON/whitespace/line-cap/reference/link/admission checks | **21/21 new maintained files**, 16 source files, 17 LLP references; all pass. |
| `git diff --check`; `git diff --exit-code -- validator validator-s4v2r validator-s4homes validator-s4shape validator-s6 showcase/lexer/fragment/ir showcase/lexer/arm-d/image` | **Pass:** protected tracked paths unchanged. |
| `npm run check` | **Pass in 6.18 s:** seven budget categories, **22/22 caps regressions**, issue format, **129 LLP docs / 4,798 references / 7,247 files**, zero errors and unchecked refs. |

[observed] Caps uses tracked-file discovery; staging is forbidden here.
The orchestrator must rerun the gate after adding these files. Explicit
new-file checks cover them now; the reference checker also sees the new refs.

[observed] All **21 new maintained files** are under `validator-layout/`:

- Thirteen library modules: `Layout/{Certificate,Checker,Artifact,Control,
  Simulation,Paths,CheckedControl,MemoryRelation,Composition,Obstructions,
  Tests,V2Boundary,Audit}.lean`.
- `scratch/Goal.lean`, `check_v2.py`, `verify.py`, `PILOT.md`.
- `lakefile.toml`, `lake-manifest.json`, `lean-toolchain`, `.gitignore`.

[observed] Generated arrays, proof probes, reassembled object, memory samples,
run/gate logs and milestone data remain ignored under `raw/layoutpf/`.
Only the new package's `.lake` contains pilot build outputs. There are no
modified tracked files and no index changes. No active pilot Lean process
remains. The deliverable is the checker, the partial proved interface and
local facts, the obstruction evidence, and this price/obligation report.
