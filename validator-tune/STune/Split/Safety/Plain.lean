import STune.Split.Safety.ControlAlgebra

/-! [inferred] Pure recipes use the generic scalar ISA theorem under the two
independently checked demands. Removed instructions contribute no target
access or machine step.
-- @ref LLP 0002.003#34-producers — discharge pure and stuttering replay rows.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal

theorem pure_accesses (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (state : Arm64.State) : Lower.accesses instruction state = [] := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem pure_pc (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (state : Arm64.State) : (Arm64.exec instruction state).pc = state.pc+4 := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem pure_memory_check (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (before after : List Nat) : Live.memory (some instruction) before after = Live.subset after before := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem scalar_after (cursor : Cursor) (instruction : Instr)
    (actual : Local.sourceOption cursor.index = some instruction)
    (supported : SPromote.PureSound.supported instruction = true) :
    ∀ q, SClean.Links.after (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
      (SClean.Position.source cursor.index) q = SPromote.Abstract.lookup q (SClean.Links.atRow cursor.block.context cursor.index).known := by
  apply after_ordinary cursor
  · intro offset equal
    rw [actual] at equal
    have same := Option.some.inj equal
    rw [same] at supported
    contradiction
  · intro load offset equal
    rw [actual] at equal
    have same := Option.some.inj equal
    rw [same] at supported
    contradiction

theorem scalar_origins (run : Run) (cursor : Cursor) (target : FragmentV1Machine.State)
    (instruction : Instr) (values next : Nat → Term)
    (actual : Local.targetOption cursor.index = some instruction)
    (checked : Symbolic.scalar instruction values = some next) (origins : Origins run cursor target) :
    SClean.LinksSound.Holds (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index)
      (Arm64.exec instruction target.machine) := by
  have supported := scalar_supported instruction values next checked
  have form := pure_form instruction supported (cursor.target_form instruction actual)
  obtain ⟨summary,effect⟩ := SClean.Split.Control.pure_effect instruction supported
  have compiled := checked
  unfold Symbolic.scalar at compiled
  cases found : SClean.Scalar.compile instruction values with
  | none => simp only [found,Bind.bind,Option.bind] at compiled; contradiction
  | some action =>
    have noLink := (SClean.PureForms.no_link instruction values action summary found effect form).2
    exact SPromote.OriginMachine.pure_unchanged _ _ _ instruction summary target.machine supported effect noLink
      (SClean.ClassifiedOrigins.names _ cursor.row cursor.links) origins

theorem row_none (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State)
    (sourceNone : Local.sourceOption cursor.index = none)
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (bases : Bases run.a environment) (heap : Heap run cursor.demand.memoryLive source target)
    (origins : Origins run cursor target)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target) : RawResult run cursor values source target := by
  have targetNone := source_none_target cursor.index sourceNone
  have first := cursor.source_live
  have second := cursor.target_live
  have memory := cursor.memory_live
  rw [sourceNone] at first memory
  rw [targetNone] at second
  have after := after_ordinary cursor (by intro offset equal; rw [sourceNone] at equal; contradiction)
    (by intro load offset equal; rw [sourceNone] at equal; contradiction)
  refine ⟨?_,⟨environment,?_,?_,bases⟩,?_,?_,sequential_pc run cursor source target sourcePC targetPC ?_ ?_⟩
  · rw [targetNone]
    intro instruction member
    cases member
  · rw [sourceStep,sourceNone]
    exact meaning_restrict _ _ _ _ _ _ left (subset_sound _ _ first)
  · rw [targetStep,targetNone]
    exact meaning_restrict _ _ _ _ _ _ right (subset_sound _ _ second)
  · rw [sourceStep,sourceNone,targetStep,targetNone]
    exact heap_restrict run _ _ source target heap (subset_sound _ _ memory)
  · rw [targetStep,targetNone]
    intro q tag known
    rw [after q] at known
    exact origins q tag known
  · rw [sourceNone]
    intro instruction member
    cases member
  · rw [targetNone]
    intro instruction member
    cases member

theorem row_scalar (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State) (instruction : Instr) (leftValues rightValues : Nat → Term)
    (actual : Local.sourceOption cursor.index = some instruction)
    (leftChecked : Symbolic.scalar instruction values.source = some leftValues)
    (rightChecked : (match Local.targetOption cursor.index with
      | none => some values.target | some candidate => Symbolic.scalar candidate values.target) = some rightValues)
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (bases : Bases run.a environment) (heap : Heap run cursor.demand.memoryLive source target)
    (origins : Origins run cursor target)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target) : RawResult run cursor ⟨leftValues,rightValues⟩ source target := by
  have supported := scalar_supported instruction values.source leftValues leftChecked
  have sourceForm := pure_form instruction supported (cursor.source_form instruction actual)
  have sourceMeaning := meaning_scalar (Forms.scalarRow cursor.demand.sourceLive cursor.demand.sourceOut instruction)
    instruction values.source leftValues environment run.a.frames source.machine left
    (cursor.source_scalar instruction values.source leftValues actual leftChecked) sourceForm leftChecked
  have memory := cursor.memory_live
  rw [actual,pure_memory_check instruction supported] at memory
  have after := scalar_after cursor instruction actual supported
  have targetEmpty : ∀ candidate ∈ (Local.targetOption cursor.index).toList, Arm64.Conformance.stores candidate target.machine = [] := by
    intro candidate member
    have selected := Option.mem_toList.mp member
    rw [selected] at rightChecked
    exact SClean.Split.Control.scalar_no_stores candidate values.target rightValues (scalar_compiled _ _ _ rightChecked) target.machine
  have targetLinear : ∀ candidate ∈ (Local.targetOption cursor.index).toList,
      (Word.exec candidate target).machine.pc = target.machine.pc+4 := by
    intro candidate member
    have selected := Option.mem_toList.mp member
    rw [selected] at rightChecked
    exact pure_pc candidate (scalar_supported _ _ _ rightChecked) target.machine
  refine ⟨?_,⟨environment,?_,?_,bases⟩,
    heap_no_stores run _ _ source target (Local.sourceOption cursor.index) (Local.targetOption cursor.index) heap
      (subset_sound _ _ memory) ?_ targetEmpty
      (source_base run cursor.index cursor.bounds.2.2 source heap.sourceBase)
      (target_base run cursor.index cursor.bounds.2.2 target heap.targetBase),?_,
    sequential_pc run cursor source target sourcePC targetPC ?_ targetLinear⟩
  · intro candidate member event eventMember
    have selected := Option.mem_toList.mp member
    rw [selected] at rightChecked
    rw [pure_accesses candidate (scalar_supported _ _ _ rightChecked) target.machine] at eventMember
    cases eventMember
  · rw [sourceStep,actual]
    exact sourceMeaning
  · cases selected : Local.targetOption cursor.index with
    | none =>
      rw [selected] at rightChecked
      cases rightChecked
      rw [targetStep,selected]
      have carried := cursor.target_live
      rw [selected] at carried
      exact meaning_restrict _ _ _ _ _ _ right (subset_sound _ _ carried)
    | some candidate =>
      rw [selected] at rightChecked
      rw [targetStep,selected]
      exact meaning_scalar (Forms.scalarRow cursor.demand.targetLive cursor.demand.targetOut candidate)
        candidate values.target rightValues environment run.a.frames target.machine right
        (cursor.target_scalar candidate values.target rightValues selected rightChecked)
        (pure_form candidate (scalar_supported _ _ _ rightChecked) (cursor.target_form candidate selected)) rightChecked
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    exact SClean.Split.Control.scalar_no_stores instruction values.source leftValues (scalar_compiled _ _ _ leftChecked) source.machine
  · intro q tag known
    rw [after q] at known
    cases selected : Local.targetOption cursor.index with
    | none =>
      rw [targetStep,selected]
      exact origins q tag known
    | some candidate =>
      rw [selected] at rightChecked
      rw [targetStep,selected]
      exact scalar_origins run cursor target candidate values.target rightValues selected rightChecked origins q tag known
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    exact pure_pc instruction supported source.machine

end STune.Split.Safety
