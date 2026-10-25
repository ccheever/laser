# R3: every configured next transition

[inferred] Lane sc-s4hr3, 2026-10-25. Governing context is
[LLP 0002.003 §11.7](../../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved)
and [§11.8](../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
Foundation is empty; the root and governing RFC remain Draft/current. This is
the requested proof checkpoint, not an accepted S4 theorem. Hand-off: none.

## Assembly and exact replacement

[observed] `R3Steps.lean` builds an exhaustive assembly from `R3/Assembly.lean`.
The assembly theorems have only the standard axioms. The instantiated headline
still reports `sorryAx` through named implementation rows. No shared module,
S3 source, receipt, frozen IR, image, or package configuration is edited.

[inferred] Orchestrator integration (after importing `S4Homes.R3Steps` into
`Attempt.lean`): replace the R3 theorem's `sorry` with exactly:

```lean
  exact R3.step_simulates p candidate image compiled homes
```

[observed] `NextSteps` is definitionally the existing `NextCorrect`. The new
module does not import `Attempt`, so that integration has no import cycle.

## Representation and transport

[observed] `R3/Representation.lean` proves:

- `representation`: S3 `StateRel` iff S4 `StateRel` and `Backed`, where `Backed`
  is exactly the removed unconditional `homeStorage` field.
- `transport_s3_step`: any S3 segment row transports when that additional entry
  premise is separately proved. It does not manufacture backing for undefined
  homes or assume a legacy certificate for the configured image.
- `dataRel_relabel`, `stateRel_relabel`, `control_instruction`: PC-only control
  transports without `Backed`; S3 `pcOnly_exec`, `Word.Segment`, the instruction
  safety predicates, and saved-link congruence are reused unchanged.
- `R3/Contracts.lean:static_of_compile`: existing configured placement/checker
  soundness supplies validation, allocation identity/validity and placement.

[observed] S3's `Simulation.Static` includes a legacy `LoweringCertificate`.
Its recipe compiler emits the zero prefix and narrow home operations. It is
not a consequence of S4 successful compilation. Therefore invoking a whole
S3 row unchanged after merely adding a representation premise would also need
an unjustified legacy certificate. Configured `ExpressionSlice` instead uses
the actual S4 builder and the existing allocator resolver.

## Named rows and next lanes

[observed] Exact types and selectors are in `R3/Contracts.lean`. All theorem
names below have prefix `Validator.Lower.FragmentV1.S4Homes.R3`. Every row
receives `(p : Program) (candidate : AllocationCandidate) (image : Image)`
`(h : Static p candidate image) (homes : HomeLaws)`. Rows marked E additionally
receive `(expressions : ExpressionCorrect p image)`. `Static.compiled` is the
successful `compiler nozeroWide` compilation, with checker consequences;
no run, successor relation or machine path is a static premise.

[inferred] Estimates are remaining single-lane minutes, not measured times.
The current checkpoint has the following rows (ten remain open):

| File / theorem | Exact conclusion | Transport boundary / changed work | Estimate |
| --- | --- | --- | --- |
| `Expressions.lean:expression_correct` | `ExpressionCorrect p image` | Local home loads widen to eight bytes; take initialization from defined `BindingRel` values, not unconditional storage. Arithmetic, field operations, labels, evaluation slots reuse S3. | 75–120 |
| `CallEntry.lean:call_entry` (E) | `CallEntryCorrect p image` | Spill and argument protocol shared; omit zero prefix, widen value-home stores/parameter reloads, establish defined-only callee relation. | 80–125 |
| `ExplicitReturn.lean:explicit_return` (E) | `ExplicitReturnCorrect p image` | Result slots and branch protocol unchanged; transport evaluation/preservation through S4 `DataRel`, configured extraction. | 35–65 |
| `ImplicitReturn.lean:implicit_return` | `ImplicitReturnCorrect p image` | Zero-word preparation and result arity unchanged. Need configured end-node/egress extraction after dropped prefix; no home accesses. | **closed**, `22:03:35Z` |
| `ReturnResume.lean:return_resume` | `ReturnResumeCorrect p image` | Saved LR unchanged; result home stores widen, undefined caller reload safety needs the interface fact below. | 65–110 after interface repair |
| `Data.lean:data_steps` (E) | `DataSteps p image` | Assign/load/store; full-width first writes initialize arbitrary backing; preserve every ancestor alias. Field widths unchanged. | 90–125 |
| `Fallthrough.lean:fallthrough` | `FallthroughSteps p image` | Successful skip/guard/fact/invariant/checkAccess erase unchanged. PC-only transport proved; configured traversal/label extraction remains. | 30–55 |
| `LoopExit.lean:loop_exit` (E) | `LoopExitSteps p image` | False test or break marker; source inversion unchanged, configured expression slice and exit routing. | 40–70 |
| `Jumps.lean:jump_steps` | `JumpSteps p image` | Break/continue words unchanged, configured nearest-loop routing/labels required. PC-only transport proved. | 35–60 |
| `Structural.lean:structural_steps` | `StructuralSteps p image` | Seq/ite/while entry, loop-head/next are zero words; configured adjacent-label extraction. S3 handled these inside statement assembly. | 35–60 |
| `Tests.lean:test_steps` (E) | `TestSteps p image` | Branch and true loop test; reuse S3 source inversion, configured expression/condition branch and full target control. S3 handled these inside statement assembly. | 40–65 |
| `Unsupported.lean:unsupported_steps` | `UnsupportedSteps p image` | Impossible lane memory statements; derive syntactic rejection from configured successful lowering. S3 did this inside statement assembly. | **closed**, `22:07:15Z` |

[observed] `frame_steps_of_cases` reuses S3 `sourceTransfer` unchanged, and
composes explicit/implicit preparation with the shared resume boundary.
`statement_steps_of_cases` exhausts every Task and Stmt constructor, reusing
S3 `loop_test_source`. `step_simulates_of_cases` partitions frame transfers.
The extra structural/test/unsupported rows expose work S3's four-row statement
assembly discharged using its legacy certificate; none is silently omitted.

## Interface requests

[inferred] Potential missing invariant, requiring resolution before closing
`return_resume`: the shared compiler still reloads **all** allocated caller
registers after a call. S3 `reload_safe_of_dataRel` obtains initialized slots
from `homeStorage`. S4 `BindingRel` constrains undefined cells only vacuously;
`ControlContext.Suspended` retains saved links and control but no register-spill
initialization. Reachable calls initialize those slots when spilling, but the
R3 theorem quantifies over every related state. This observation does not yet
constitute a formal counterexample to the whole theorem.

[inferred] Proposed minimal repair to shared `Relation.lean`, if this gap is
confirmed: retain only suspended register spill initialization, rather than
restoring unconditional home storage:

```diff
@@
   suspendedControl : ControlContext.Suspended p image a s.machine.mem s.initialized ir.frame.function ir.callers
+  suspendedRegisters : ∀ caller ∈ ir.callers,
+    ∀ layout ∈ image.allocation.frames, layout.function = caller.frame.function →
+    ∀ home ∈ layout.homes, home.register.isSome = true →
+      SlotInitialized s (homeAddress a layout home)
@@
 theorem of_s3 (p : Program) (image : Image) (a : EntryInput) (ir : Config)
     (s : FragmentV1Machine.State) (h : FragmentV1.StateRel p image a ir s) :
     StateRel p image a ir s := by
-  exact { h with }
+  refine { h with suspendedRegisters := ?_ }
+  intro caller hc layout hl hf home hh _
+  exact (h.homeStorage caller.frame
+    (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)) layout hl hf home hh).1
```

[inferred] R4 ingress proves it vacuously; R3 call entry establishes it from
spill-all stores; memory updates preserve it; resume pops it. Relation
transformers in this lane currently target the frozen shared interface.
No shared edit has been made. Further proof or a counterexample is pending.
The proposed `of_s3` field proof was checked in the temporary integration probe.
If the shared field is added, this lane's explicit record constructor in
`ReadOnly.dataRel_readOnly` also needs:

```lean
    suspendedRegisters := by
      simpa only [withPC, initialized, SlotInitialized] using related.suspendedRegisters
```

[inferred] The other relation helpers use record updates and retain this
field definitionally. The orchestrator should rebuild all row modules after
any shared relation change.

## UTC milestones

[observed] `date -u` start: `2026-10-25T21:51:47Z`.
First 45-minute split deadline: `22:36:47Z`; one-hour reassessment:
`22:51:47Z`; stop proving: `23:51:47Z`; hard deadline: `2026-10-26T00:21:47Z`.

[observed] Representation and PC-only transport built by
`2026-10-25T21:54:07Z` (`lake build S4Homes.R3.Representation`, 510 jobs).
`representation`, `control_instruction`, `transport_s3_step` report only
`propext`, `Quot.sound`.

[observed] Split/assembly building by `2026-10-25T21:55:56Z`
(`lake build S4Homes.R3Steps`, 706 jobs). All three assembly axiom reports
contain only allowed standard axioms; the instantiated headline correctly
reports `sorryAx`. Twelve named row bodies are open at this checkpoint.

[observed] Configured compilation/stream extraction and resolver transport
built by `2026-10-25T22:03:35Z`: `R3/Resolution.lean` and
`R3/ResolverTransport.lean`. `compiled_symbolic`, `static_resolution`,
`gatherLabels_transport`, `resolveItems_transport` and
`resolved_instruction_slice` have only the standard three axioms.
The latter directly applies S3 `Simulation.Frames.resolved_instruction_slice`.

[observed] **Implicit return closed** at `2026-10-25T22:03:35Z`:
`lake build S4Homes.R3.ImplicitReturn` passes (1,018 jobs), and
`implicit_return` has exactly the standard three axioms. Its helper cone
contains no admission. `EndLabels`, `Functions`, `RecipeSyntax` and
`ImplicitLocation` adapt S3's syntax proofs to actual executable builder
types; `ResolverTransport` shares S3's label/slice proofs. The return body
is a zero-word segment and does not need initialized undefined homes.
Eleven named implementation rows remain open.


[observed] **Unsupported lane-memory row closed** at
`2026-10-25T22:07:15Z`: `lake build S4Homes.R3.Unsupported` passes
(1,070 jobs); `unsupported_steps` has only the standard three axioms.
`LaneFree.lean` proves successful configured lowering excludes lane-memory
statements throughout the function tree, then reuses S3 `function_at_node`
and control-head inversion. Ten named implementation bodies remain open.

[observed] Further reusable closed leaves, all with only allowed axioms:

- `HomeTransport.readHome_recipe` / `writeHome_recipe`: actual S4 direct,
  register and indirect wide home syntax.
- `HomeTransport.readHome_value` / `readHome_s3_value`: the result register
  equals S3's canonical live value; no undefined-home backing assumption.
- `HomeRead.defined_home_read`: every defined active binding has a safe wide
  direct/register/indirect read recovering its canonical bits. Indirect
  safety comes from the initialized pointer and ancestor slot in `BindingRel`.
- `ReadOnly.dataRel_readOnly`: preserve the complete S4 data relation across
  memory-preserving loads/scratch changes, reusing S3 binding/link congruence.
- `ReloadObstruction.undefined_bindings`: all undefined direct bindings impose
  no memory/initialization obligation; `direct_reload_requires_initialized`
  and `uninitialized_direct_reload_unsafe` prove an actual wide reload needs
  all eight initialized bytes. These isolate the missing premise, without
  claiming a full compiled-program counterexample.

## Checkpoint assessment and remaining work

[observed] This checkpoint finishes before the one-hour reassessment time.
The report therefore records the assessment now; no one-hour or two-hour
milestone was reached. The first-45-minute split requirement is met.

[inferred] Revised remaining estimate: about **9–14 lane-hours** distributed
across the ten named open rows, allowing reuse of the configured stream,
resolver, home-read and relation helpers. This is greater than the original
R3 parent-row estimate: removing the legacy certificate premise exposes
configured syntax-extraction work, and arbitrary related return states need
the suspended-spill initialization fact. No remaining whole-row closure is
claimed to be a mere application of S3's theorem. The split is suitable for
independent next lanes; `return_resume` first needs the interface request
resolved. This is an orchestrator-brief inference, not a human confirmation.

[inferred] Implementation choices beyond the brief: namespace `S4Homes.R3`;
three explicit extra statement rows (`structural_steps`, `test_steps`,
`unsupported_steps`) to expose cases S3 discharged inside its legacy assembly;
a configured successful-compilation `Static` rather than an assumed legacy
certificate; executable-builder ↔ certificate-item resolver transport;
closing implicit return and unsupported syntax first; proposing the narrow
suspended-register invariant while leaving shared files unchanged.

[observed] New files only: `R3Steps.lean`, this report, and the 27 modules
under `R3/`: `Assembly`, `Build`, `CallEntry`, `Contracts`, `Data`, `EndLabels`,
`ExplicitReturn`, `Expressions`, `Fallthrough`, `Functions`, `HomeRead`,
`HomeTransport`, `ImplicitLocation`, `ImplicitReturn`, `Jumps`, `LaneFree`,
`LoopExit`, `ReadOnly`, `RecipeSyntax`, `ReloadObstruction`, `Representation`,
`Resolution`, `ResolverTransport`, `ReturnResume`, `Structural`, `Tests`,
`Unsupported`. The maximum source length is 473 lines. No commit or staging
operation was performed. Shared modules remain unchanged.

## Verification commands and results

[observed] Commands run from `validator-s4homes/` unless otherwise stated.
Build job counts include replayed warm dependencies, not newly elaborated
source counts. Development failures were ordinary proof/type/syntax errors;
each module's final listed build passed.

| Command | Final result |
| --- | --- |
| `lake build S4Homes.R3.Representation` | pass, 510 jobs; three displayed axioms reports contain no admission |
| `lake build S4Homes.R3.Contracts` | pass, 685 jobs; configured static extraction |
| `lake build S4Homes.R3.Build` | pass, 686 jobs |
| `lake build S4Homes.R3.Resolution` | pass, 998 jobs (after two development failures) |
| `lake build S4Homes.R3.ResolverTransport` | pass, 999 jobs (after reserved-identifier correction) |
| `lake build S4Homes.R3.EndLabels` | pass, 687 jobs (after two option-branch proof corrections) |
| `lake build S4Homes.R3.Functions` | pass, 687 jobs |
| `lake build S4Homes.R3.RecipeSyntax` | pass, 687 jobs |
| `lake build S4Homes.R3.ImplicitLocation` | pass, 1,014 jobs (after bind/representation/destructuring corrections) |
| `lake build S4Homes.R3.ImplicitReturn` | pass, 1,018 jobs; closed row, no admissions |
| `lake build S4Homes.R3.LaneFree` | pass, 1,069 jobs (after induction-pattern/entry-branch correction) |
| `lake build S4Homes.R3.Unsupported` | pass, 1,070 jobs; closed row, no admissions |
| `lake build S4Homes.R3.HomeTransport` | pass, 719 jobs (after width-branch and conjunction extraction corrections) |
| `lake build S4Homes.R3.HomeRead` | pass, 723 jobs (after dependent-width/entry-congruence corrections); generic defined-home safety |
| `lake build S4Homes.R3.ReadOnly` | pass, 686 jobs |
| `lake build S4Homes.R3.ReloadObstruction` | pass, 686 jobs |
| `lake build S4Homes.R3Steps` | pass, initially 706 jobs, finally 1,145 jobs; instantiated headline correctly reports `sorryAx` |
| `lake env lean /tmp/sc-s4hr3-integration.lean` | pass; exact replacement has `Attempt.NextCorrect` type, proposed `of_s3` spill-field proof typechecks; assembly/closed-row axiom reports checked. Initial temporary probe had two namespace-name corrections. |
| Python source-length assertion | pass, all 28 new Lean modules ≤ 1,500 lines; maximum 473 |
| `lake build` (`validator/`, final default S3 build) | pass, 4,394 jobs; exact admission audit 0; 26,632 reachable declarations, no project overrides; owned module audit 127 declarations; 1,501 Lean sources checked |
| `npm run check` (repo root) | pass, 22/22 caps regression tests; issue format passed; 127 LLP docs / 2,159 refs / 4,163 tracked files; 0 errors, 0 unchecked; 4.56 s |

[observed] The first aggregate build let Lake elaborate the twelve small row
stubs concurrently. Subsequent new/changed module builds were issued in
sequence, with dependencies warm. No detached shell/process, clean, cache
removal or raw monitor was used. All individual Lean elaborations completed
in seconds; no memory-limit interruption was needed. `/usr/bin/time -l` could
not read sandboxed `kern.clockrate`, so no peak-RSS measurement is claimed.

[observed] `npm run check` sees tracked files only. User lane rules prohibit
`git add`; the orchestrator must stage the new files and rerun it. The new
Lean files were directly built and separately checked against the line cap.
The admission inventory is ten new leaf `sorry` bodies, plus the untouched
shared `Attempt.lean` parent holes. The requested integration removes its
R3 parent hole and leaves the ten named leaf obligations visible.


[observed] S3 default build completed by `2026-10-25T22:18:23Z`.
`git diff --stat` is empty: all requested changes are new files. The initial
Representation target invocation had a nested-path setup error, corrected
before its successful build. A requested `ps` RSS inspection was denied by
the sandbox; no RSS result is claimed. The S3 audit completed successfully.

[observed] **End:** `2026-10-25T22:19:10Z` (27 minutes 23 seconds from start).
The requested split checkpoint, exact-type integration check, two complete
rows and reusable transport leaves are delivered. Full R3 remains unproved;
no accepted S4 artifact or timing claim is made.
