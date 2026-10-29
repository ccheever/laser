import STune.Split.Safety.ControlFacts

/-! [inferred] Actual conditional decisions select mapped successors. Calls
write the composed return coordinate; RET uses its separately interpreted
saved origin and the prior layer's checked parent edge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain real PCs required by subsequent address producers.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal
  SClean.Position.point Certificate.point Certificate.kept Certificate.source Certificate.target

theorem exec_conditional_pc (instruction : Instr) (off : Addr) (offset : ControlFacts.offset instruction = some off)
    (state : Arm64.State) :
    (Arm64.exec instruction state).pc = if GuardMeaning.predicate instruction state then state.pc+off else state.pc+4 := by
  cases instruction <;> simp only [ControlFacts.offset] at offset
  all_goals first | contradiction | skip
  all_goals cases offset; rfl

theorem offset_noncall (instruction : Instr) (off : Addr) (offset : ControlFacts.offset instruction = some off) :
    SPromote.Static.isCall instruction = false := by
  cases instruction <;> simp only [ControlFacts.offset] at offset <;> first | contradiction | rfl

theorem branch_pc (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (link : Bool) (off newOff : Addr)
    (actual : Local.sourceOption cursor.index = some (.branch link off))
    (selected : Local.targetOption cursor.index = some (.branch link newOff))
    (relocation : newOff = Certificate.displacement (SClean.Position.point cursor.index) off)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target)
    (next : Nat × Nat) (_member : next ∈ cursor.row.successors) (bound : next.2 < 8985)
    (nextPC : (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2)) :
    PC run next.2 (targetStep cursor target) := by
  have sourceEq : (sourceStep cursor source).machine.pc = source.machine.pc+off := by rw [sourceStep,actual]; cases link <;> rfl
  have targetEq : (targetStep cursor target).machine.pc = target.machine.pc+newOff := by rw [targetStep,selected]; cases link <;> rfl
  rw [sourceEq,sourcePC] at nextPC
  have destination := relative_destination run.a.imageBase _ _ off (clean_index_bound next.2 bound) nextPC
  change (targetStep cursor target).machine.pc = _
  rw [targetEq,targetPC,relocation]
  exact mapped_relative run.a.imageBase _ _ off (clean_index_bound next.2 bound) destination

theorem conditional_pc (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (instruction other : Instr) (off newOff : Addr)
    (actual : Local.sourceOption cursor.index = some instruction) (selected : Local.targetOption cursor.index = some other)
    (sourceOffset : ControlFacts.offset instruction = some off) (targetOffset : ControlFacts.offset other = some newOff)
    (relocation : newOff = Certificate.displacement (SClean.Position.point cursor.index) off)
    (predicates : GuardMeaning.predicate instruction source.machine = GuardMeaning.predicate other target.machine)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target)
    (next : Nat × Nat) (_member : next ∈ cursor.row.successors) (bound : next.2 < 8985)
    (nextPC : (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2)) :
    PC run next.2 (targetStep cursor target) := by
  have sourceEq : (sourceStep cursor source).machine.pc =
      if GuardMeaning.predicate instruction source.machine then source.machine.pc+off else source.machine.pc+4 := by
    rw [sourceStep,actual]
    exact exec_conditional_pc instruction off sourceOffset source.machine
  have targetEq : (targetStep cursor target).machine.pc =
      if GuardMeaning.predicate instruction source.machine then target.machine.pc+newOff else target.machine.pc+4 := by
    rw [targetStep,selected]
    change (Arm64.exec other target.machine).pc = _
    rw [exec_conditional_pc other newOff targetOffset target.machine,←predicates]
  have currentBound := clean_index_bound cursor.index cursor.bounds.2.2
  have nextBound := clean_index_bound next.2 bound
  cases decision : GuardMeaning.predicate instruction source.machine with
  | true =>
    rw [sourceEq,decision] at nextPC
    simp only [↓reduceIte] at nextPC
    rw [sourcePC] at nextPC
    have destination := relative_destination run.a.imageBase _ _ off nextBound nextPC
    change (targetStep cursor target).machine.pc = _
    rw [targetEq,decision]
    simp only [↓reduceIte]
    rw [targetPC,relocation]
    exact mapped_relative run.a.imageBase _ _ off nextBound destination
  | false =>
    rw [sourceEq,decision] at nextPC
    simp only [Bool.false_eq_true,↓reduceIte] at nextPC
    have sequential : run.a.imageBase+BitVec.ofNat 64 (4*(SClean.Position.point cursor.index+1)) =
        run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2) := by
      rw [←nextPC,sourcePC]
      simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
      rfl
    have same := clean_pc_equal run.a.imageBase _ _ (by omega) (by omega) sequential
    have step := Sound.step (SClean.Position.point cursor.index) currentBound
    rw [(target_candidate cursor.index other selected).2.1] at step
    simp only [↓reduceIte] at step
    change (targetStep cursor target).machine.pc = _
    rw [targetEq,decision]
    simp only [Bool.false_eq_true,↓reduceIte]
    rw [targetPC,←same,step]
    simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
    rfl

theorem noncall_origins (run : Run) (cursor : Cursor) (target : FragmentV1Machine.State)
    (instruction other : Instr) (sourceForm : ControlForm instruction) (targetForm : ControlForm other)
    (actual : Local.sourceOption cursor.index = some instruction) (selected : Local.targetOption cursor.index = some other)
    (sourceNoncall : SPromote.Static.isCall instruction = false) (targetNoncall : SPromote.Static.isCall other = false)
    (origins : Origins run cursor target) : AfterOrigins run cursor (targetStep cursor target) := by
  have after := after_ordinary cursor (by
      intro off equal
      rw [actual] at equal
      have same := Option.some.inj equal
      rw [same] at sourceNoncall
      contradiction) (by
      intro load off equal
      rw [actual] at equal
      have same := Option.some.inj equal
      rw [same] at sourceForm
      cases sourceForm)
  have frame : SPromote.WordView.view 3238 run.a.frames (Arm64.exec other target.machine) =
      SPromote.WordView.view 3238 run.a.frames target.machine := by
    cases targetForm <;> first | contradiction | rfl
  rw [targetStep,selected]
  intro q tag known
  rw [after q] at known
  change SPromote.WordView.view 3238 run.a.frames (Arm64.exec other target.machine) q = _
  rw [frame]
  exact origins q tag known

theorem call_origins (run : Run) (cursor : Cursor) (target : FragmentV1Machine.State)
    (off newOff : Addr) (actual : Local.sourceOption cursor.index = some (.branch true off))
    (selected : Local.targetOption cursor.index = some (.branch true newOff))
    (origins : Origins run cursor target) (pc : PC run cursor.index target) :
    AfterOrigins run cursor (targetStep cursor target) := by
  obtain ⟨oldOff,original⟩ := OriginKinds.original_call cursor.index cursor.bounds.2.2 off actual
  have pointer := composed_link run cursor.index cursor.bounds.2.2 target.machine
    (source_candidate cursor.index _ actual).1 (target_candidate cursor.index _ selected).2.1 pc
  have after := SClean.LinksSound.call (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index)
    cursor.row target.machine newOff origins (by rw [cursor.coordinates.2]; exact pointer)
  rw [targetStep,selected]
  intro q tag known
  rw [original] at known
  exact after q tag known

theorem return_pc (run : Run) (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source target : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (origins : Origins run cursor target)
    (actual : Local.sourceOption cursor.index = some (.branchReg 30 true))
    (next : Nat × Nat) (member : next ∈ cursor.row.successors) (_bound : next.2 < 8985)
    (_nextPC : (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2)) :
    PC run next.2 (targetStep cursor target) := by
  have original := OriginKinds.original_return cursor.index cursor.bounds.2.2 actual
  have selected := ControlFacts.return_target cursor actual
  have known := SClean.ReturnSelection.checked _ cursor.row cursor.links invariant.origins.reachable
    (by rw [cursor.coordinates.2]; exact original)
  rw [cursor.coordinates.1] at known
  have successors := cursor.source_valid.successors
  rw [original] at successors
  rw [successors] at member
  change next ∈ (match (SClean.Demand.frame cursor.row.context).parent with
    | some (context,index) => [(context,index+1)] | none => []) at member
  rw [cursor.coordinates.1] at member
  cases parent : (SClean.Demand.frame cursor.block.context).parent with
  | none => rw [parent] at member; cases member
  | some pair =>
    obtain ⟨context,call⟩ := pair
    rw [parent] at member
    cases List.mem_singleton.mp member
    have returnKnown : SPromote.Abstract.lookup 30 (SClean.Links.atRow cursor.block.context cursor.index).known = some (call+1) := by
      simpa only [parent,Option.map_some,Option.getD_some] using known
    have value := origins 30 (call+1) returnKnown
    change target.machine.x 30 = codeOrigin run (call+1) at value
    change (targetStep cursor target).machine.pc = _
    rw [targetStep,selected]
    change target.machine.x 30 = _
    rw [value]
    simp only [codeOrigin,show call+1 ≠ 0 by omega,↓reduceIte]

end STune.Split.Safety
