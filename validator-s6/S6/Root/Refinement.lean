import S6.Root.IR
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] Generic source-to-image closure retains Refines' complete entry
prefix, image coverage, IR/machine refinement and universal ABI guarantee.
The lex_spans joints remain explicit hypotheses until their lane closes them.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 removes the front end only after source root closure.
-/
namespace S6.Root
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.LexSpans
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- The source completes on the same input and matches the particular machine
run/observation supplied by RefinesAt, with the complete LexOut and shared heap. -/
def SourceRefinesAt (image : FragmentV1Machine.Artifact) (a : EntryInput) (m : Mem)
    (ir : Config) (initial : FragmentV1Machine.State) : Prop :=
  ∃ irFuel machineFuel irResult machineResult observation values out final,
    run lexerS3 irFuel ir = irResult ∧ observeResult a irResult = some observation ∧
    image.model.run machineFuel initial = some machineResult ∧
    image.model.normalReturn machineResult ∧
    image.model.observation a machineResult = some observation ∧
    irResult.outcome = .returned values ∧
    SourceRun a m out final ∧ Surface.returnValues out.value = .ok values ∧
    irResult.config.state.mem = final.context.heap.mem ∧
    irResult.config.state.initialized = final.context.heap.initialized ∧
    sourceObservation a final out = some observation

/-- Every admitted root IR failure has an equal-code source failure with all
memory/init bits retained. The root alone closes the empty source continuation. -/
def SourceTraps (a : EntryInput) (m : Mem) (ir : Config) : Prop :=
  ∀ stopped trapped outcome code,
    Joint.Within lexSpansFn (bodyEntry ir) stopped →
    step lexerS3 stopped = .halt outcome trapped → Joint.FailureCode outcome code →
    ∃ final : Scope,
      Exec fullLayouts fullProgram (sourceStart a m)
        (final.machine (.failed (.trap code)) []) ∧
      SharedStateAgree lexSpansFn ir.frame trapped.state final.context

theorem source_traps_of (trap : Joint.Trap lexSpansFn lexSpans LexSpansEntry)
    (input : InputContract lexerS3 a m) (started : entryStart lexerS3 a m = .ok ir) :
    SourceTraps a m ir := by
  intro stopped trapped outcome code within halted failure
  obtain ⟨final,path,shared⟩ := trap a (bodyEntry ir) (sourceEntry a m)
    (root_body_ready started) (root_body_entry input started)
    stopped trapped outcome code within halted failure
  exact ⟨final,path.exec,shared⟩

theorem source_refines_at_of (normal : Joint.Normal lexSpansFn lexSpans LexSpansEntry)
    (input : InputContract lexerS3 a m) (started : entryStart lexerS3 a m = .ok ir)
    (refines : RefinesAt lexerS3 image.model a ir initial) :
    SourceRefinesAt image a m ir initial := by
  obtain ⟨_,_,irFuel,machineFuel,irResult,machineResult,observation,
    executed,observed,machineRun,machineNormal,machineObserved,_⟩ := refines
  obtain ⟨values,out,final,outcome,source,returned,mem,initialized,projection⟩ :=
    source_to_ir normal input started executed observed
  exact ⟨irFuel,machineFuel,irResult,machineResult,observation,values,out,final,
    executed,observed,machineRun,machineNormal,machineObserved,outcome,source,returned,
    mem,initialized,projection.trans observed⟩

/-- Same quantifier prefix and entry predicates as Refines, with source
completion/observation and all admitted root traps added to its conclusion.
RefinesAt retains all its safety conjuncts; the universal ABI suffix is retained. -/
def SourceRefines (image : FragmentV1Machine.Artifact) : Prop :=
  ProgramContract lexerS3 ∧ FragmentV1Machine.Compatible image lexerS3 ∧
  FragmentV1Machine.Coverage lexerS3 image ∧
  ∀ a m initial, InputContract lexerS3 a m →
    MachineEntry lexerS3 image.model.mem image.model.initialized image.model.reg a m initial →
    FragmentV1Machine.ArtifactEntryFor lexerS3 image a initial →
    ∃ ir, entryStart lexerS3 a m = .ok ir ∧ RefinesAt lexerS3 image.model a ir initial ∧
      SourceRefinesAt image a m ir initial ∧ SourceTraps a m ir ∧
      ∀ fuel final, FragmentV1Machine.run fuel initial = some final →
        FragmentV1Machine.ExternalReturnOnlyAtCompletion image.words fuel initial →
        FragmentV1Machine.ABIFrame initial.machine final.machine ∧
        FragmentV1Machine.ReservedConstant fuel initial

theorem source_refines_of (normal : Joint.Normal lexSpansFn lexSpans LexSpansEntry)
    (trap : Joint.Trap lexSpansFn lexSpans LexSpansEntry)
    (image : FragmentV1Machine.Artifact) (proved : Refines lexerS3 image) : SourceRefines image := by
  refine ⟨proved.1,proved.2.1,proved.2.2.1,?_⟩
  intro a m initial input machineEntry artifactEntry
  obtain ⟨ir,started,refines,abi⟩ := proved.2.2.2 a m initial input machineEntry artifactEntry
  exact ⟨ir,started,refines,source_refines_at_of normal input started refines,
    source_traps_of trap input started,abi⟩

end S6.Root
