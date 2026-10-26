# V2 entry transport lane

[observed] Lane `sc-s4vent`, UTC start `2026-10-26T01:31:06Z`; entry-row
build complete by `2026-10-26T01:43:22Z`. The one-hour reassessment and
two-hour proof-stop milestones were not reached. No staging or commit.

[observed] `Entry.lean` proves:

```lean
entry_transport (validated : shapeProgram.validate = .ok ()) : EntryTransport
entry_transport_of_compile
  (compiled : compiler.compile shapeProgram = .ok shapeImage) : EntryTransport
```

[observed] The validation premise is discharged by the existing compilation
row through `program_contract_of_compile`; it is not an additional input
assumption or an independent residual row. `EntryAssembly.lean` proves the
canonical `Refines lexerS3 shapeImage.toArtifact` from compilation, its
certificate and `SemanticRows`, with no entry hypothesis. Compilation,
certificate and the six scan/root rows remain outside this lane.

[observed] `prepared_start` executes the actual common `start` preparation,
allocating each function's own locals and copying the same two input values.
`frozen_prepared` and `variant_prepared` lift it to the real `entryStart` calls.
Both use precisely the same `a,m`; their memory and initialization functions
agree exactly. `prepared_pair` supplies both `FrameReady` proofs, exact binding
lookup, scalar reads, caller descriptors, constant descriptors, aliases and
public memory. `prepared_pools` proves readiness of the actual selected
threshold placement, including exact bytes and initialized bits. Sources:
the five new Lean modules and their successful kernel builds.

[observed] These roots have no suspended callers or inout parameters, so the
`CellMap` owns no cells. Every root local is fresh private storage; distinct
cell numbers, bounded cells/roots, coherent record roots, unassigned
nonparameters and absence of live caller collisions are proved. Private-cell
counts and numbers need not match. The root body is not normalized or run.

## Interface requests

[inferred] The orchestrator can discharge the existing row in `Attempt.lean`
with these shared edits, which this lane deliberately leaves unapplied:

1. Import `S4Shape.V2.Entry`.
2. Remove `entry : EntryTransport` from `StaticRows`.
3. Replace `substitution_and_composition static.entry` with
   `substitution_and_composition (entry_transport_of_compile static.compiles)`.
4. Change the `StaticRows` constructor in this lane's `EntryAssembly.lean`
   from `⟨compiled,certificate,entry_transport_of_compile compiled⟩` to
   `⟨compiled,certificate⟩` after removing the field.
5. Import `S4Shape.V2.EntryAssembly` into `Axioms.lean` and include
   `entry_transport`, `entry_transport_of_compile` and the revised assembly
   in the existing package audit. `EntryAssembly.lean` already
   checks eleven new proof cones against the three permitted axioms.

[inferred] No further entry proof work remains after compilation supplies
validation. The independent validation lane retains its existing estimate
in `SPLIT.md` (45–90 lane-minutes); this lane does not reassign or duplicate it.

## Files and verification

[observed] New sources only: `EntryAllocation.lean` (176 lines),
`EntryPreparation.lean` (144), `EntryPools.lean` (64), `Entry.lean` (108),
`EntryAssembly.lean` (35), plus this note. No existing file changed. The
frozen IR, canonical predicates, S3 implementation/audit, default targets
and shared V2 assemblies are untouched (`git diff --exit-code` passed).

[observed] Successful targeted builds, from `validator-s4shape/`:

| Command | Result |
| --- | --- |
| `lake build S4Shape.V2.EntryAllocation --log-level=error` | Pass, 530 jobs |
| `lake build S4Shape.V2.EntryPreparation --log-level=error` | Pass, 2,680 jobs |
| `lake build S4Shape.V2.EntryPools --log-level=error` | Pass, 2,683 jobs |
| `lake build S4Shape.V2.Entry --log-level=error` | Pass, 4,324 jobs |
| `lake build S4Shape.V2.EntryAssembly --log-level=error` | Pass, final import-minimal module: 4,360 jobs |
| `lake env lean -M 30000 S4Shape/V2/EntryAssembly.lean` | Pass, 11 checked cones, zero admissions; all three headline prints contain only `propext`, `Classical.choice`, `Quot.sound` |
| Default `lake build --log-level=error` | Pass, 4,446 jobs; existing package audit retained |
| Default `lake build --log-level=error` in unchanged `validator/` | Pass, 4,394 jobs, including `Validator.S3.Axioms` (143 s) |
| `npm run check` (final) | Pass, 4.98 s, 22/22 regressions, 127 LLP docs / 2,738 refs / 4,636 files, zero errors or unchecked refs |
| `git diff --check`; scoped `git diff --exit-code`; independent Python cap/whitespace inventory | Pass; five new Lean sources and this note checked separately |

[observed] The final foreground audit replay's sampled peak child RSS was
1,691,893,760 bytes (1.69 GB); the largest final-check sample was
3,019,407,360 bytes (3.02 GB), in the unchanged S3 audit. `ps` was denied by
the sandbox, so a temporary
foreground Python wrapper used libproc on its own launched child tree and
would interrupt a recorded child exceeding 40 GB. No detached work, concurrent
Lean processes, cleanup, remote commands, held-out reads or timings were used.

[observed] The first repository gate passed in 5.18 seconds: seven budget
categories, 22/22 regression tests, issue format and 127 LLP documents /
2,738 references / 4,635 files, zero errors or unchecked references. Its
tracked-file limitation remains: these new files are unstaged. A separate
Python inventory checked all five sources for the 1,500-line cap, final
newline and clean whitespace; all passed. `git diff --check` passed.

[observed] Development-only failed probes/builds are not passing verification:
one temporary probe used the wrong output path and another requested absent
library names; allocation proof fixes corrected Boolean lookup inference,
zero-addition, record layout and state projections; preparation fixes handled
the input distinctness guard, zero-addition, qualified read lemmas, pure Except
returns and a reserved identifier; pool fixes used the exact getElem! lemma;
the paired theorem was wrapped in `Nonempty` because `EntryPair` is a Type.
Every retained declaration subsequently passed the builds and axiom audit.
The failed verification commands were the initial
`lake build S4Shape.V2.EntryAllocation`, development repetitions of the five
targeted build commands listed above, and
`lake env lean -M 30000 ../raw/s4vent/Probe.lean`. The probe is not a dependency.

## Decisions beyond the brief

[inferred] Reuse compilation's validation evidence rather than independently
prove the already assigned validation row. Prove generic allocation-root
coherence and two-scalar frame preparation to avoid reducing the optimizer or
root body. Share that preparation proof between F and V2. Use an empty owned
cell map at the no-caller/no-inout root, as allowed by the existing relation.
Supply a separate assembly theorem without editing another lane's files.
No additional process gate, rule or design decision is introduced.

[observed] Final verification complete and lane end: `2026-10-26T01:49:28Z`.
Elapsed time was under nineteen minutes; no one-hour or two-hour reassessment
was due. The full V2 theorem still awaits the existing compilation,
certificate and six semantic rows; no additional entry subrow is open.
