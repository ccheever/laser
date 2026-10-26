# Integration update: literal V2

[observed] The quote integration replaces the caller construction hypotheses
below with literal definitions. `caller_normal_forms` proves the retained
interface by `rfl`; `shape_compiles`, `shape_certificate` and all four compilation
rows now have no hypotheses. The current assembly needs only `SemanticRows`.
See [V2-QUOTE-NOTES.md](V2-QUOTE-NOTES.md) for the exact boundary, checks and
verification. The construction-repair request and conditional handoff below
are historical; generator equality is now a build check, not a theorem.

# V2 exact compilation lane

[inferred] Scope: new modules under `S4Shape/V2/`; LLP 0002.003 §11.5,
§11.7, §11.8 and LOWERING.md govern this lane. Foundation is empty. The
frozen IR, canonical predicates, compiler and S3 sources stay unchanged.

[observed] `CheckedCompilation.lean` now proves the four exact original-V2
compilation subrows, `shape_compiles` and `shape_certificate` **given only
`CallerNormalForms`**. Its seven final axiom reports contain only `propext`,
`Classical.choice` and `Quot.sound`. The normal-form certificate itself is
closed. This is the brief's smaller-row fallback; the original-V2 rows are
not parameter-free results.

## Construction interface

[observed] Direct kernel snapshot checks of the actual V2 root fail, including
the fresh-label projection. Runtime agreement does not prove the equalities.
`raw/Opaque.lean` also rejects the simple equation
`Rewrite.same (.local "a") (.local "b") = false`: `same` calls `reprStr`,
which reaches opaque partial pretty-printing code in Lean's
`Init/Data/Format/Basic.lean` (`spaceUptoLine'`, `be`). Separately, direct
normalization of `Rewrite.compact` gets stuck in range-loop proof transports.
The existing emit/ident proofs use range-loop rewrite lemmas instead.

[inferred] The bounded fallback quotes scan/root normal forms as candidate
Function data. `CallerNormalForms` contains precisely:

```lean
scan : shapeScan = compilationScan
root : shapeRoot = compilationRoot
```

[observed] `compilation_emit_eq` and `compilation_ident_eq` prove the other
changed functions equal explicit bodies/locals using existing closed proofs.
`compilation_program_eq` and `compilation_allocation_eq` transport the entire
actual V2 program/allocation from only `CallerNormalForms`. No execution,
compilation or certificate premise is hidden in that interface.

## Interface requests

[inferred] Replace representation-string comparison in the shared shape
constructor with a total expression comparator, and express compaction's
range loop with kernel-computable folds (or provide exact constructor
normal-form theorems). This lane cannot change the shared Rewrite module.
The pending two equalities must not be asserted from runtime equality or
hashes. The assembly can be reused after a shared constructor repair.

## UTC milestones

[observed] `date -u` readings:

- Start: 2026-10-26T01:30:11Z.
- All eighteen normal-form frame checks passed: 2026-10-26T01:45:25Z.

- Eighteen bounded lowering checks plus assembly passed (660 jobs): 2026-10-26T01:49:51Z.

[observed] All eighteen validation leaves and their assembly pass (640 jobs).
The final assembly rewrites cached checks before reducing binds; unrestricted
bind simplification had reopened executable checks and was interrupted.

## Verification ledger

[observed] Commands run from `validator-s4shape/`, with `LEAN_NUM_THREADS=1`
and the package's `-M 30000` limit, unless otherwise stated:

| Command | Result |
|---|---|
| `lake build S4Shape.V2.Frames.F17` | PASS, 639 jobs; eighteen frame-plan and frame-check proofs |
| `lake build S4Shape.V2.Lowered` | PASS, 660 jobs; eighteen lowerer snapshots and assembly |
| `lake build S4Shape.V2.Validation` | PASS, 640 jobs; eighteen function checks, declaration prefix and assembly |
| `lake build S4Shape.V2.Resolution` | PASS, 784 jobs; eighteen label maps and bounded instruction/node/call checks |
| `lake build S4Shape.V2.CompilationImage` | PASS, 3,064 jobs; original image/source-lookup transport |
| `lake build S4Shape.V2.Certificate.F17` | PASS, 1,136 jobs; eighteen independent certificate lowerer checks |
| `lake build S4Shape.V2.Certificate` | PASS, 3,254 jobs; closed normal-form lowering certificate |
| `lake build S4Shape.V2.CheckedCompilation` | PASS, 3,277 jobs; exact original-V2 row, compilation and certificate assemblies over two constructor equalities |
| `lake env lean -M 30000 raw/CompilationAudit.lean` | PASS; eight result cones, canonical original constants/types, zero admissions; only the standard three axioms |
| `lake build` in `validator-s4shape/` | PASS, 4,446 jobs; default canonical audit: 44 result cones and 27 encoding blocks, zero admissions |
| `lake build` in `validator/` | PASS, 4,394 jobs; S3 admission/implementation/source audit clean (26,632 reachable declarations, 1,501 sources) |
| `npm run check` at repository root | PASS, 22/22 regressions; issues valid; 127 LLP docs, 2,876 refs in 4,775 tracked files, zero errors/unchecked; 4.52 seconds |
| Final Python scope/line-cap assertions | PASS: 145 new files, all under V2; 144 Lean files, maximum 108 lines; zero tracked-file edits |

[observed] Development failures were retained only under ignored `raw/`:
initial `lake build`/probe invocations from the repository root lacked a Lake
configuration; original caller lowering and field projections failed kernel
conversion; `CompilationData` initially used a nonexistent `Program.ext`;
frame checks exposed compaction's proof transports; allocation-plan assembly
needed explicit frame offset/size rewrites; validation assembly initially used
reserved `prefix`, a local snapshot with unresolved metavariables, and an
invalid definitional conversion for `forIn`. All source-level failures above
were corrected before the successful builds reported in the table.

[observed] Direct Lean diagnostics: `raw/Probe.lean` showed runtime agreement
only; `raw/Fields.lean`, `raw/Fields2.lean`, and `raw/Opaque.lean` rejected
unproved conversions. `raw/Whnf.lean` and `raw/EntryReduce.lean` inspected stuck
reductions (exit 0, not compiler proofs). An initial `raw/Reduce.lean` probe
hit the recursion limit; its longer normalization retry was interrupted.
The tracing `Fields.lean` retry also failed. Validation retries that reopened
executable checks were interrupted; a direct validation diagnostic was also
interrupted. `raw/Prefix.lean` first had an invalid diagnostic `liftIO`, then
passed after its removal. These are not counted as completed proof checks.

[observed] Live `ps -o pid,ppid,rss,etime,command -ax` was sandbox-denied.
All processes stayed in the foreground, one Lake/Lean command at a time.
No cleanup, detached process, staging, commit, remote command, held-out input,
timing or frozen/S3/shared-module edit was used.

## Residual estimates and decisions

[inferred] The two residuals are `CallerNormalForms.scan` and
`CallerNormalForms.root` above. Estimate **30–60 minutes each after a shared
constructor repair**, plus **30–60 minutes** for that repair and coordinated
rebuilds. These estimates assume a total comparator and kernel-computable
compaction produce the same measured function trees. Proving the equalities
against the existing opaque pretty printer is not priced; runtime equality
cannot discharge them.

[inferred] Decisions beyond the brief: use the explicitly authorized smaller-row
fallback at the source-construction boundary; quote only scan/root, while
proving emit/ident constructor equalities from their existing proofs; and
parameterize the existing image literal by allocation and source lookup so its
actual instructions and metadata remain the final compilation target. The
normal-form program is proof scaffolding, not a replacement specification or
an accepted new V2 variant. No shared or assembly module was edited.

[inferred] Assembly handoff: import `S4Shape.V2.CheckedCompilation`; given
`forms : CallerNormalForms`, use `shape_compilation_rows forms` for the four
subrows, `shape_compiles forms` for `StaticRows.compiles`, and
`shape_certificate forms` for `StaticRows.certificate`. The orchestrator must
supply the two constructor equalities (or repair/re-pin the constructor) before
these become parameter-free original-V2 results.

[observed] Resolution passed all eighteen label extensions and bounded
instruction/node/call checks: `lake build S4Shape.V2.Resolution`, 784 jobs,
UTC `2026-10-26T02:20:05Z`.

[observed] The bounded native diagnostic `lake env lean -M 30000
raw/Profile.lean` passed (exit 0), with 706 true and 300 false representation
comparisons in an instrumented copy of the constructor. For example, it
compares `c@1484 == 0x20` with `c@1484 == 0x09`, and a local token count with
literal zero. Self-equality rewrites alone therefore do not remove the opaque
comparisons. These counts are diagnostic observations, not source-equality
proofs; only the two explicit normal-form hypotheses remain the interface.

## One-hour checkpoint

[observed] UTC `2026-10-26T02:30:28Z` (start + 1 hour 17 seconds): all
normal-form validation, eighteen frame checks/allocation assembly, eighteen
lowering checks, eighteen label extensions, bounded resolution and the image
view/transport passed. `lake build S4Shape.V2.CompilationImage` passed,
3,064 jobs. The image view reuses the original words/instructions and
parameterizes only allocation and node/call source lookup. Structural
congruence avoids comparing distinct complete images during rewrite matching.

[observed] Open: eighteen independent certificate function checks, certificate
assembly, final actual-V2 row assembly and verification. Original actual-V2
results still require precisely `CallerNormalForms.scan` and `.root`.

[inferred] Revised lane estimate: 15–25 minutes to finish the remaining checked
assembly and final builds/audits. The constructor equalities remain 30–60
minutes each after the shared constructor repair described above.

[observed] Independent certificate function checks passed by
`2026-10-26T02:33:46Z`; the certificate and final original-V2 assemblies passed
by `2026-10-26T02:37:26Z`. The direct type/axiom audit passed afterward.
Image-view development retries were interrupted/restructured to reuse numeric
image projections and use structural congruence; ambiguous metaprogram terms,
missing `congrArg₂`, and an untyped field predicate were corrected before the
successful final build. These failed/interrupted retries are not proof results.

## Files and final status

[observed] Created 144 Lean modules and this notes file, all under
`validator-s4shape/S4Shape/V2/`. The six serial `F00`–`F17` chains are
`Frames/`, `Lowered/`, `Labelled/`, `Resolved/`, `Validation/`, and
`Certificate/`. Resolution adds 23 `Resolved/Blocks/` modules
(F00 C00–C05; F06 C00–C04; F10 C00–C03; F17 C00–C07).
The thirteen helper/assembly modules are `AllocationSnapshots`, `Snapshots`,
`CompilationData`, `CheckedAllocation`, `CompilationImage`, `Lowered`,
`ResolutionSnapshot`, `ResolvedSupport`, `Resolution`, `ValidationSupport`,
`Validation`, `Certificate`, and `CheckedCompilation`. Existing files were
not edited. All files remain untracked; no staging or commit was performed.

[observed] All requested static work is assembled over the two named constructor
subrows. The exact original-V2 `shape_compiles` and `shape_certificate` still
have `forms : CallerNormalForms` as a parameter; there is no unconditional
claim. The existing canonical headline assembly is unchanged for the
orchestrator to wire. The frozen IR, S3 image/theorem/audit and canonical
relations remain unchanged. No admissions, axioms or native decision proofs
were added. The package/default S3 audits and repository check pass.

[observed] `npm run check` sees tracked files only, so its 4,775-file inventory
does not include these new files. Every new Lean module was built through
`S4Shape.V2.CheckedCompilation`; the separate direct audit checked its exact
actual-V2 types and all eight result cones. The orchestrator can rerun the
repository gate after staging, as the brief requires.

[observed] Verification finished before the two-hour proof stop. The one-hour
checkpoint above is the only elapsed budget milestone reached.

[observed] End UTC (`date -u`): **2026-10-26T02:46:09Z**.
