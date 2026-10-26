# V2 and V2-lite through the proved recipe compiler

[observed] Lane `sc-s4vint`, base `e3087930`, 2026-10-26. All three requested
proof targets are complete in the new sibling package `validator-s4v2r/`.
Its three dependencies are the requested local validator, homes and shape
packages; Lake deduplicates the validator dependency. No alternate layout,
existing source/configuration change, commit or staging operation was needed.

[observed] The public results are conditional exactly on the source semantic
rows requested in the brief. Every compilation, allocation, validation, entry,
placement, encoding, literal and machine-lowering fact is closed. Both headlines
print exactly `propext`, `Classical.choice`, `Quot.sound`.

[inferred] Governing context: LLP 0002.003 §§3.1–3.4, 11.5, 11.7, 11.8 and
LLP 0002.003.001 §§1–3, with empty foundation and Draft/current design. The
brief's decisions are the orchestrator's, not human ratification. The frozen
lexer remains the specification.

## Results and public interfaces

[observed] `S4V2R.recipe_lowering` in `S4V2R/Lowering.lean` takes an arbitrary
program `p`, allocation, image, successful `compiler atomicWide` compile fact,
`ProgramContract p`, `SourceComplete p` and coverage, and proves canonical
`Refines p image.toArtifact`. It uses `Recipe.rows_of_compile` and
`Recipe.next_of_rows`, the existing finite-run/ABI assembly, and recipe ingress.
The same-region memory bridge restores the caller's exact IR memory. No
instruction recipe is reproved.

[observed] `S4V2R.V2.lexer_recipe_refines` specializes that adapter to the
literal V2 program and concludes `Refines lexerS3 image.toArtifact` from only
the recipe compile fact, `SourceComplete shapeProgram` and the existing
`V2.SameEntryObservation`. Contract, placement, coverage and canonical entry
transport are derived. `V2/Assembly.lean` then supplies source completion and
observations through V2's existing `substitution_and_composition`:

```lean
S4V2R.V2.lexer_shape_recipe_refines_of_rows :
  S4Shape.V2.SemanticRows →
  Refines lexerS3 S4V2R.V2.shapeRecipeImage.toArtifact
```

[observed] Lite's paired root entry, source completion and canonical transport
are proved in `Lite/{Boundary,Composition,Entry}.lean`, reusing the existing
root preparation and pool facts. Its public assembly instantiates the closed
callee emit/ident refinements internally:

```lean
S4V2R.Lite.lexer_lite_recipe_refines_of_rows :
  ∀ (_ : S4Shape.Callee.Lite.ScanRows)
    (R : S4Shape.Callee.RootRelated S4Shape.Callee.Lite.program LaserFragment.fn_935),
    S4Shape.Callee.Lite.RootRows R →
    Refines lexerS3 S4V2R.Lite.liteRecipeImage.toArtifact
```

[observed] There is no additional semantic or static hypothesis. The recipe
rows consume compilation directly, so a separate base-S3
`LoweringCertificate` is not needed. The configured compiler's scalar and
loop-preparation checks are proved for lite alongside validation and allocation.

## Image pins and measured prototypes

[observed] Each `Image.lean` defines the actual `compiler atomicWide`
`compile_with` match on the canonical source program and allocation. Each
`DeployedImage.lean` proves successful compilation and equality with the
independently checked staged snapshot. `Literal.lean` pins every word and its
count; `MetadataLiteral.lean` pins entry offset, code words/bitmap, pool offset,
frame bytes and alignment. Hashes below cover all little-endian words, including
pool bytes and padding.

| Image | Code words | Total words | Bytes | SHA-256 |
|---|---:|---:|---:|---|
| `V2.shapeRecipeImage` | 8,246 | 8,324 | 33,296 | `f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf` |
| `Lite.liteRecipeImage` | 9,645 | 9,723 | 38,892 | `027b3c9eca126162507c393cca3c3a2643a0320f2031a2336242ede4be08b41c` |

[observed] Both reserve the frozen 25,904-byte frame, with image alignment 16.
The planned extents are 19,872 and 25,184 bytes respectively. Both retain only
the original 309-byte threshold pool, followed by three padding bytes.

[observed] Both prototype byte files are recorded locally on `sc-s4meas`
(`b6a602cf`) under `showcase/lexer/arm-d/experiments/raw/lite/`:
`v2-recipe.bin` and `v2-lite-recipe.bin`. Their complete bytes are identical
to exports of the actual new compiler images. Counts and digests also equal
`images.json`; each digest/extent appears in all 18 corresponding timing rows
across the two recorded sessions (36 bindings checked). The kernel literal
proofs independently establish equality to those prototype word lists.
Sources: new `raw/{export.log,image-comparison.json,*-checked.bin}` and the
measurement lane's `images.json` / `session-{1,2}.jsonl`. No benchmark input,
held-out input or new timing was used by this lane.

## Proof staging and memory

[observed] V2 reuses its proved compilation-view and checked-allocation
equalities. Lite has independently checked frames and an unconditional
allocation-plan equality; function checks rewrite that equality before kernel
reduction. Both variants follow the existing recipe stage pattern: per-function
lowering, label maps, bounded resolution, bounded encoding and placement.

[observed] A monolithic lite scan validation hit the 30,000 MB heap limit.
`Lite/Stage/Validation/Bounded.lean` factors the unchanged static checker into
sequence, conditional and loop composition. Kernel checks seal leaves of at
most 32 statements; condition/annotation headers, static frames, parameter
checks and the complete call DAG remain checked. Native evaluation chooses
partitions and quotes frame data; every generated proof is kernel-checked.
The resulting scan/root modules passed in 138 / 152 seconds. Lite's final scan
label extension is split into eight slices (seven at most 1,024 items and a
final remainder), composed with the existing `gatherLabels_append_ok`.

[observed] One foreground Lean invocation at a time, using `LEAN_NUM_THREADS=1`.
Every new-package module has a 30,000 MB heap cap. `ps` was sandbox-denied;
libproc samples identified only this lane's Lean children. Largest recorded
sample was about 24 GiB; the scan validation heap-limit failure was corrected
by splitting rather than raising the limit. No detached process, cache clean,
full-closure kernel replay, remote command or subagent was used.

[observed] This worktree initially lacked build artifacts. Coherent local
caches were copied from `sc-s4sp` / `sc-s4rgate`; byte comparisons found zero
differences in their 1,479 validator, 474 shape and 915 homes Lean sources.
An initial partial build mixed newly linked libraries with copied proof traces;
restoring a coherent validator cache enabled ordinary Lake builds. The copied
S3/homes SourceAudit trace files were moved into new-package `raw/` before the
final default builds, forcing their root-dependent audit modules to rebuild
against this worktree. Sources and audit conditions were unchanged.

## Verification ledger

[observed] Job counts include cached/replayed dependencies, not theorem counts.
All Lake commands below used `LEAN_NUM_THREADS=1`. Unless a package is named,
they ran from `validator-s4v2r/`.

| Command / check | Result |
|---|---|
| `lake build S4V2R.V2.Lowering --log-level=error` | Pass, 5,332 jobs; generic and canonical recipe adapters |
| `lake build S4V2R.V2.Assembly S4V2R.V2.Literal S4V2R.V2.MetadataLiteral S4V2R.Lite.Entry S4V2R.Lite.Stage.CheckedAllocation --log-level=error` | Pass, 5,510 jobs; V2 headline/literals and lite entry/allocation |
| `lake build S4V2R.Lite.Stage.Checked --log-level=error` | Pass, 3,330 jobs; all lite static checks, bounded scan/root validation |
| `lake build S4V2R.Axioms --log-level=error` | Pass, 5,686 jobs; both complete compiler/image chains and headlines |
| Default `lake build --log-level=error` | Pass, 5,686 jobs |
| `lake env lean -M 30000 raw/Export.lean` | Pass; exports both actual compile-match images via `#eval` |
| Independent Python actual/prototype byte and SHA comparison | Pass, 2/2 complete images, zero differing bytes; counts/hashes above |
| Independent Python prototype metadata / timing binding comparison | Pass, 2 metadata entries and all 36 corresponding timing rows |
| Default `lake build --log-level=error` in `validator/` | Pass, 4,394 jobs; fresh local SourceAudit and S3 zero-admission audit |
| Default `lake build --log-level=error` in `validator-s4homes/` | Pass, 5,043 jobs; fresh local SourceAudit and homes/recipe audit |
| Default `lake build --log-level=error` in `validator-s4shape/` | Pass, 4,710 jobs |
| Independent new-source cap/whitespace inventory | Pass, 280 Lean files; maximum 629 lines; no trailing whitespace |

[observed] `S4V2R.Axioms` checks 30 proof cones and both complete headline
types by definitional equality. It reports zero admissions; both headline
`#print axioms` outputs are exactly the standard three. Logs are retained in
ignored `raw/`, including ordinary default-build logs and the image comparison.

[observed] Development failures are not counted as passing checks. Early
root-CWD Lake invocations failed configuration lookup; incomplete cache builds
were interrupted through their owned foreground sessions. Direct Lean probes
found missing namespace qualifications, an allocation-alias rewrite and an
ambiguous `appendFunction`; the final ordinary builds check the corrected files.
The first combined lite build reported the tuple-hole construction and missing
emit/ident compilation-view rewrites, plus the scan validation heap cap. These
were fixed by `refine`, explicit proved equalities and bounded validation.
The bounded helper needed monadic simplification, a non-reserved helper name,
a nested `do`, and comma-delimited frame-quotation syntax. A first export driver
collided with imported experiment `main`; the successful namespaced `#eval`
driver avoids that collision. No failed or admitted declaration is in the final
headlines' audited closures.

## Files, decisions and interface requests

[observed] All 285 new non-ignored files are under `validator-s4v2r/`:

- `.gitignore`, `lakefile.toml`, `lake-manifest.json`, `lean-toolchain`, this note.
- `S4V2R/{Lowering,Axioms}.lean`.
- `S4V2R/V2/{Lowering,Image,DeployedImage,Literal,MetadataLiteral,Assembly}.lean`;
  107 modules under `V2/Stage/`.
- `S4V2R/Lite/{Boundary,Composition,Entry,Image,DeployedImage,Literal,MetadataLiteral,Assembly}.lean`;
  157 modules under `Lite/Stage/`, including frames and bounded validation.

[observed] **Interface requests: none.** No file under the existing shape,
homes or validator source trees was edited. In particular, Callee and ScanJoint,
the frozen IR, S3 and Rust/`ARM_D_IMAGE` wiring are untouched. Generated build
data, debug drivers, exported bytes and logs are confined to ignored `.lake/`
and `raw/`.

[inferred] Decisions beyond the brief: use `S4V2R.V2` / `S4V2R.Lite` namespaces;
keep separate per-variant stage modules; reuse V2's checked compilation view by
its proved equalities; check lite frames independently and rewrite the plan
before function checking; use the existing V2 base image as the unreachable
match fallback, excluded by compile success; split large static validation into
32-statement leaves and lite's final scan label map into eight slices; impose
the 30,000 MB heap cap. These affect packaging/proof staging only.

[observed] Against the brief: target 1 complete; target 2 complete with exact
measured-image identity; target 3 complete with exactly the callee lemma's
remaining rows. V2's five source semantic families and lite's callee rows remain
explicit hypotheses, assigned to the other lanes. No unconditional source-row
closure, deployment receipt, new performance measurement or Rust integration is
claimed by this lane.

## UTC milestones and one-hour checkpoint

[observed] Timestamps were read with `date -u`; checkpoint recorded 17 seconds
after the one-hour mark. The proof cutoff was 09:44:42Z and deadline 09:59:42Z.

| UTC, 2026-10-26 | Milestone |
|---|---|
| 07:29:42Z | Start, base/scope/deadlines recorded |
| 07:39:47Z | Generic lowering kernel check recorded |
| 07:50:34Z | Target 1 ordinary Lake build passes |
| 08:27:19Z | Target 2 and lite entry/allocation verified by passing combined build |
| 08:29:59Z | One-hour checkpoint below |
| 08:37:40Z | Bounded lite scan validation passes |
| 08:40:05Z | All lite static checks pass |
| 08:44:22Z | All 18 lite recipe function checks pass |
| 08:51:03Z | Lite label maps, including eight scan slices, pass |
| 09:06:38Z | Target 3 and full 30-cone package audit pass; all requested proofs closed |
| 09:08:19Z | Both actual images exported; exact prototype bytes/hashes subsequently verified |
| 09:11:42Z | Fresh local S3 default audit passes |
| 09:13:02Z | Fresh local homes/recipe default audit passes |
| 09:13:26Z | Shape default build passes |
| 09:14:41Z | New package default build passes |

[observed] One-hour checkpoint: targets 1 and 2 closed; lite entry and checked
allocation passed; its first 16 function validations passed, while the frozen
scan's monolithic check had hit the heap cap. Remaining: bounded scan/root
validation, lite recipe compilation, literal/headline, defaults/audits and npm.
[inferred] Revised remaining estimate then: 35–65 minutes (validation 5–15,
compilation 20–35, assembly/audits/report 10–15). Work continued without a
fallback or scope reduction, and all proof targets closed before the cutoff.

## Final repository checks and handoff

[observed] Final checks at `2026-10-26T09:17:43Z`:

| Command / check | Result |
|---|---|
| `npm run check` | Pass in 5.23 s; 7 budget categories, 22/22 regressions, issues, 128 LLP documents / 3,814 refs / 5,737 files, zero errors or unchecked refs |
| `git diff --check` | Pass |
| `git diff --exit-code -- validator validator-s4homes validator-s4shape showcase/lexer/fragment/ir showcase/lexer/arm-d/image showcase/lexer/arm-d/src` | Pass; protected source/deployment trees unchanged |
| Independent inventory of all new non-ignored files | Pass; 285 files, including 280 Lean sources, all within source caps and without trailing whitespace |
| `git check-ignore` for new-package build outputs and raw drivers | Pass; generated artifacts remain ignored |
| `git status --short` | Only `?? validator-s4v2r/` |

[observed] The repository gate inspects tracked files. Staging was explicitly
forbidden, so the 285 new files remain untracked; the orchestrator must rerun
`npm run check` after adding them. Their Lean compilation/audits and independent
cap/whitespace checks above include the new files. No commit, staging, Rust
wiring or external publication was performed.

[observed] End `2026-10-26T09:17:43Z` (`date -u`), before the 2h15 proof cutoff and 2h30
deadline. All assigned targets are complete. Remaining source-row hypotheses
and subsequent gate/Rust deployment work are the other lanes' scope.
