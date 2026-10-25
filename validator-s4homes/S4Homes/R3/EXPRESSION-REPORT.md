# Lane sc-s4r3expr: expression simulation

[observed] Start: `2026-10-25T22:23:49Z` (`date -u`). Governing context:
LLP 0002.003 §§11.5, 11.7, 11.8, `S4HOMES-SPLIT.md`, and the whole
`S4Homes/R3-SPLIT.md`. Foundation is empty; the governing documents remain
Draft/current. This report is the requested lane handoff, not an S4 acceptance.

## Result

[observed] `R3.expression_correct` is proved with exactly the stated `Static`
and `HomeLaws` premises. It covers every successful expression builder run,
its machine segment and value, the complete data relation, the evaluation
footprint, and all earlier temporary slots. No expression-correctness premise
is assumed in this row. `lake env lean S4Homes/R3/Expressions.lean` reports
only `propext`, `Classical.choice`, `Quot.sound`.

[observed] `R3.expressionCorrect_to_r4` bridges R3's configured context to
R4's fixed-options context. Its axiom report has the same three axioms.
`R4.terminal_expressions` now applies this bridge to `R3.expression_correct`
and `R3.static_of_compile`. The unrelated `terminal_syntax` admission is
unchanged and remains the owning syntax lane's work.

## Proof transport and decisions

[observed] The internal modules adapt S3's
`Validator/Lower/FragmentV1/Simulation/Expressions/` proof. Arithmetic,
comparison, count/cast, short-circuit and range composition retain S3's proof
structure. Context, validation and compact-load helpers are re-exported
unchanged where their types already match. `R3.HomeTransport` supplies the
wide home syntax and canonical value theorem. `R3.ReadOnly` supplies complete
read-only relation transport. The local load safety proof uses defined
`BindingRel` values and initialized indirect pointers, matching the existing
`R3.HomeRead` proof; it imposes no backing obligation on undefined homes.
The `R3.Representation.DataRel` and `R3.RecipeSyntax.ActionCode` interfaces
are reused. Expression slices have no statement/end-node extraction need.

[observed] `ExpressionProof.MemoryRelation.stateRel_memoryFrame` preserves
`suspendedRegisters`: every suspended register-home slot is permanent, so the
proved byte/initialization frame transports its initialization. The read-only
case delegates to `R3.dataRel_readOnly`, which also retains the field.

[inferred] Choices beyond the brief: use the namespace
`R3.ExpressionProof`; keep S3's `Certificate.Context` as internal metadata;
use a fixed-options expression view over the actual allocator `BuildState`;
prove that view equal to `S4Homes.expression (wideContext ctx)` by structural
recursion. This avoids assuming S3's incompatible legacy certificate.
The concrete home laws suffice directly, so the public `HomeLaws` parameter
is retained but not needed internally. No shared interface change is needed.

## Integration

[observed] `R3Steps.lean` already imports `R3.Expressions`; no assembly edit is
needed. `Attempt.lean` already contains the correct one-line R3 assembly:

```lean
  exact R3.step_simulates p candidate image compiled homes
```

[observed] `R4/Terminal.lean` now replaces only `terminal_expressions`'s
admission with:

```lean
  exact R3.expressionCorrect_to_r4 p candidate image
    (R3.expression_correct p candidate image (R3.static_of_compile p candidate image compiled) homes)
```

[observed] No new sub-row admissions, axioms or `native_decide` are introduced.
Other lanes' rows and all shared definitions remain unchanged. Full R3/S4
completion still depends on their owners; this lane claims only its two rows.

## Files

[observed] Changed: `R3/Expressions.lean`, `R4/Terminal.lean`.
New: `R3/ExpressionBridge.lean`, this report, and the following 46 modules
under `R3/ExpressionProof/`:

`Configured`, `Window`, `ReadOnly`, `Slices`, `Results`, `Context`, `Inputs`,
`Literals`, `HomeCode`, `LoadFrame`, `Locals`, `Validation`, `LengthInputs`,
`Split`, `Pure`, `PureCode`, `LeafCode`, `Length`, `Shape`, `Unary`, `Wrappers`,
`BinaryTail`, `BinaryPure`, `BooleanTail`, `BinaryResult`, `SlotGeometry`,
`StorageFrame`, `MemoryRelation`, `SpillFrame`, `SpillRelation`, `Spill`,
`BuilderFrame`, `BuilderExpression`, `SiblingSlices`, `ControlSlices`,
`Reload`, `Induction`, `Binary`, `ShortCircuit`, `RangeDomain`, `ControlPost`,
`RangeTest`, `RangeBlocks`, `RangeBody`, `Range`, `Complete`.

## Verification and development failures

[observed] All Lean commands run from `validator-s4homes/`, except the two
mistaken invocations explicitly recorded below. Each module in the 46-module
list above was built individually in dependency order with
`lake --log-level=error build S4Homes.R3.ExpressionProof.<module>`.
All 46 passed; the final `Complete` build reports 879 jobs. Job counts include
warm dependencies. No parallel agent, commit, staging, clean, detached build,
raw monitor, remote command, timing or held-out input was used.

| Command | Result |
| --- | --- |
| `lake build S4Homes.R3.ExpressionProof.Configured` | Initial setup failures, then pass (834 jobs) |
| Individual dependency-order module builds, command above | 46/46 pass; ordinary builder namespace, syntax, context unfolding and value-packaging errors corrected before successful builds |
| `lake --log-level=error build S4Homes.R3.Expressions` | Pass, 880 jobs; one initial slice unfolding correction |
| `lake --log-level=error build S4Homes.R3.ExpressionBridge` | Pass, 1,082 jobs |
| `lake env lean S4Homes/R3/Expressions.lean` | Pass; exactly the three allowed axioms |
| `lake env lean S4Homes/R3/ExpressionBridge.lean` | Pass; exactly the three allowed axioms |

[observed] Setup mistakes: an initial `lake build ...` from the repository
root failed because it has no Lake configuration. A later `lake -d
validator-s4homes ...` from that root selected the wrong root toolchain
(4.35.0), began rebuilding dependencies, and hit a deterministic kernel
timeout in `Validator/Lower/ImagePaths.lean`. It was interrupted. All later
commands run with the sibling package as working directory and report Lean
4.34.1. A first correct-toolchain rebuild was also interrupted to remove an
unneeded heavy resolver import before retrying the targeted expression build.
No source under `validator/` was edited. `ps` RSS inspection was denied by
the sandbox; no measured peak memory is claimed. The new proof modules each
elaborate in at most a few seconds.

## UTC milestones

[observed] Start: `2026-10-25T22:23:49Z`.
Plan: `2026-10-25T22:25:10Z`.
R3 row closed: `2026-10-25T22:36:54Z`.
R3 row and R4 bridge axiom reports checked: `2026-10-25T22:38:04Z`.
Further verification and the end timestamp are appended below.

[observed] `npm run check`: pass, 22/22 caps regression tests; issue format
passed; 127 LLP documents, 2,251 references in 4,132 tracked files, zero
errors or unchecked references; 5.13 seconds. New files are untracked because
lane rules prohibit staging, so the orchestrator must add them and rerun caps.
A direct Python assertion checked all 49 changed/new Lean files: each is
within 1,500 lines and has no trailing whitespace; maximum 223 lines.
`git diff --check` passed.

[observed] Cache repair: the terminal build began regenerating unchanged
lowered, labelled and resolved S3 snapshots. It was interrupted rather than
continuing redundant work. A Python byte comparison found all 1,479 Lean
sources under `validator/`, `lean-toolchain`, `lakefile.toml` and
`lake-manifest.json` identical to `/Users/ccheever/projects/laser/validator`;
one independently rebuilt resolver block's `.olean` was also byte-identical.
`cp -cR /Users/ccheever/projects/laser/validator/.lake/build/.
validator/.lake/build/` restored those matching warm artifacts locally at
`2026-10-25T22:52:12Z`, without deleting `.lake` or writing outside this
worktree. Normal Lake builds and the admission audit are rerun below.
This cache restoration is an additional implementation choice beyond the
brief, using its authorized read-only access to other local worktrees.

[observed] `python3 -I showcase/lexer/arm-d/check_literal.py`: pass;
17,785 words / 71,140 bytes, unchanged SHA-256
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`.

## Final verification and closure

[observed] After removing an unused copied helper and cleaning comments,
all 46 expression-proof modules were rebuilt individually in dependency order
and passed again. The subsequent target builds all passed:

| Command (from `validator-s4homes/`) | Result |
| --- | --- |
| `lake --log-level=error build S4Homes.R3.Expressions` | Pass, 880 jobs, `22:53:07Z` |
| `lake --log-level=error build S4Homes.R3.ExpressionBridge` | Pass, 1,082 jobs, `22:53:08Z` |
| `lake --log-level=error build S4Homes.R4.Terminal` | Pass, 1,439 jobs; R4 row closed `22:53:26Z` |
| `lake --log-level=error build S4Homes.R3Steps` | Pass, 1,300 jobs, `22:53:29Z` |
| `lake --log-level=error build S4Homes.Attempt` | Pass, 3,821 jobs, `22:53:39Z` |
| `lake env lean /tmp/sc-s4r3expr-axioms.lean` | Pass, `22:53:55Z`; two exact-type examples and five axiom reports |

[observed] The temporary integration probe checks the exact public types of
both requested rows. `R3.expression_correct`, `R3.expressionCorrect_to_r4`,
`R4.terminal_expressions` and
`R3.ExpressionProof.stateRel_memoryFrame` each report exactly
`propext`, `Classical.choice`, `Quot.sound`. Its fifth report,
`R3.step_simulates`, correctly retains `sorryAx` from other lanes' rows.
There are no open sub-rows or requested interface changes for this lane.

[observed] Final incumbent checks from `validator/`:
`lake --log-level=error build` passes all 4,394 jobs.
`lake env lean Validator/S3/Axioms.lean` freshly reruns the audit and passes:
exact admission audit zero; 26,632 reachable declarations with no project
overrides; 127 owned declarations with no direct admissions or added axioms;
1,501 Lean sources checked. S3's source, theorem, receipt and image are intact.

[observed] Final `npm run check` passes in 4.77 seconds: 22/22 cap regressions,
issue format passed, 127 LLP documents / 2,251 references / 4,132 tracked files,
zero errors or unchecked references. Final `git diff --check` passes.
A fresh Python check confirms all 49 changed/new Lean files are within the
1,500-line cap (maximum 223), have no trailing whitespace, and remain within
the allowed edit scope: only `R3/Expressions.lean` and `R4/Terminal.lean` are
tracked modifications; all new files are under `R3/`. No git index operation
or commit was performed. The orchestrator must stage the new files and rerun
caps, as the lane rules require.

[observed] All timestamps above are on 2026-10-25 UTC. End: `2026-10-25T22:55:31Z`.
The lane finished before the one-hour reassessment; no one-hour or two-hour
checkpoint was reached. Both assigned rows are closed; the remaining R3
rows, terminal syntax and exact S4 image compilation belong to other lanes.
