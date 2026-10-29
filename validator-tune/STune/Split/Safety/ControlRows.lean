import STune.Split.Safety.ControlPC

/-! [inferred] Local control rows establish the additional PC and link facts
needed by later accesses. Calls follow the actual callee path; no post-call
GP summary is used as BL semantics.
-- @ref LLP 0002.003#34-producers — close actual branch, call and return support for safety.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem row_conditional (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (instruction other : Instr) (guard : Symbolic.Guard)
    (actual : Local.sourceOption cursor.index = some instruction) (selected : Local.targetOption cursor.index = some other)
    (first : Guards.guard instruction (Replay.interpret before).source = some guard)
    (second : Guards.guard other (Replay.interpret before).target = some guard)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor (Replay.interpret before) source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  obtain ⟨sourceForm,off,sourceOffset⟩ := ControlFacts.guard_form instruction _ guard first
  obtain ⟨targetForm,newOff,targetOffset⟩ := ControlFacts.guard_form other _ guard second
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [selected] at targetLive
  have firstMeaning := GuardMeaning.sound _ _ environment run.a.frames source.machine instruction guard left
    (ControlFacts.needed instruction off sourceOffset _ _ _ _ sourceLive) first
  have secondMeaning := GuardMeaning.sound _ _ environment run.a.frames target.machine other guard right
    (ControlFacts.needed other newOff targetOffset _ _ _ _ targetLive) second
  have predicates := firstMeaning.symm.trans secondMeaning
  have sourceNoncall := offset_noncall instruction off sourceOffset
  have targetNoncall := offset_noncall other newOff targetOffset
  have relocation := ControlFacts.displacement cursor instruction other off newOff actual selected sourceOffset targetOffset
  have result := row_control run cursor (Replay.interpret before) environment source target instruction other sourceForm targetForm actual selected
    left right bases active.heap
    (noncall_origins run cursor target instruction other sourceForm targetForm actual selected sourceNoncall targetNoncall active.origins)
    (conditional_pc run cursor source target instruction other off newOff actual selected sourceOffset targetOffset relocation predicates sourcePC active.pc)
  simpa only [controlValues,sourceNoncall,targetNoncall,Bool.false_eq_true,↓reduceIte] using result

theorem row_jump (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (off : Addr)
    (actual : Local.sourceOption cursor.index = some (.branch false off))
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor (Replay.interpret before) source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  obtain ⟨newOff,selected,relocation⟩ := ControlFacts.branch_target cursor false off actual
  have result := row_control run cursor (Replay.interpret before) environment source target (.branch false off) (.branch false newOff)
    (.jump off) (.jump newOff) actual selected left right bases active.heap
    (noncall_origins run cursor target _ _ (.jump off) (.jump newOff) actual selected rfl rfl active.origins)
    (branch_pc run cursor source target false off newOff actual selected relocation sourcePC active.pc)
  simpa only [controlValues,SPromote.Static.isCall,Bool.false_eq_true,↓reduceIte] using result

theorem row_call (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (off : Addr)
    (actual : Local.sourceOption cursor.index = some (.branch true off))
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor
      ⟨Replay.update (Replay.interpret before).source 30 zero,Replay.update (Replay.interpret before).target 30 zero⟩ source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  obtain ⟨newOff,selected,relocation⟩ := ControlFacts.branch_target cursor true off actual
  have result := row_control run cursor (Replay.interpret before) environment source target (.branch true off) (.branch true newOff)
    (.call off) (.call newOff) actual selected left right bases active.heap
    (call_origins run cursor target off newOff actual selected active.origins active.pc)
    (branch_pc run cursor source target true off newOff actual selected relocation sourcePC active.pc)
  simpa only [controlValues,SPromote.Static.isCall,↓reduceIte] using result

theorem row_return (run : Run) (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source target : FragmentV1Machine.State)
    (before : Replay.State) (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (active : Active run cursor before source target)
    (actual : Local.sourceOption cursor.index = some (.branchReg 30 true)) :
    RawResult run cursor (Replay.interpret before) source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  have selected := ControlFacts.return_target cursor actual
  have result := row_control run cursor (Replay.interpret before) environment source target (.branchReg 30 true) (.branchReg 30 true)
    .returned .returned actual selected left right bases active.heap
    (noncall_origins run cursor target _ _ .returned .returned actual selected rfl rfl active.origins)
    (return_pc run old cursor sources source target invariant active.origins actual)
  simpa only [controlValues,SPromote.Static.isCall,Bool.false_eq_true,↓reduceIte] using result

end STune.Split.Safety
