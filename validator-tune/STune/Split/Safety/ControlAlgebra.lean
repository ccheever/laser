import STune.Split.Safety.Invariant

/-! [inferred] Algebra for the composed shrinking map. These lemmas use
actual source successors and checked target offsets; no target location or
safety row is a premise.
-- @ref LLP 0002.003#34-producers — preserve the PCs needed by later pool address formation.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.point SClean.Position.kept SClean.Position.source SClean.Position.target
  Certificate.point Certificate.kept Certificate.target Certificate.source

theorem control_checked (index : Nat) (bound : index < 6027) : Checker.control index = true := by
  have checked := Sound.checked index bound
  simp only [Checker.check,Bool.and_eq_true,and_assoc] at checked
  obtain ⟨_,_,_,_,_,_,control,_⟩ := checked
  exact control

theorem source_none_target (index : Nat) (actual : Local.sourceOption index = none) : Local.targetOption index = none := by
  unfold Local.sourceOption SClean.Split.Safety.targetOption at actual
  unfold Local.targetOption
  split
  · rename_i kept
    rw [if_pos kept] at actual
    contradiction
  · rfl

theorem selected_eq (index : Nat) (source : Instr) (actual : Local.sourceOption index = some source) :
    Local.targetOption index = Certificate.selected (SClean.Position.point index) := by
  have kept := (source_candidate index source actual).1
  simp only [Local.targetOption,kept,↓reduceIte]

theorem clean_pc_equal (base : Addr) (left right : Nat) (leftBound : left < 6028) (rightBound : right < 6028)
    (equal : base+BitVec.ofNat 64 (4*left) = base+BitVec.ofNat 64 (4*right)) : left = right := by
  have bits : BitVec.ofNat 64 (4*left) = BitVec.ofNat 64 (4*right) := by bv_omega
  have numeric := congrArg BitVec.toNat bits
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega : 4*left < 2^64),Nat.mod_eq_of_lt (by omega : 4*right < 2^64)] at numeric
  omega

theorem mapped_relative (base : Addr) (index next : Nat) (offset : Addr) (bound : next < 6027)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    (base+BitVec.ofNat 64 (4*Certificate.point index))+Certificate.displacement index offset =
      base+BitVec.ofNat 64 (4*Certificate.point next) := by
  rw [Sound.relative,destination]
  unfold Certificate.bytePoint
  rw [if_pos (by omega),show (4*next)/4 = next by omega,show (4*next)%4 = 0 by omega,Nat.add_zero]

theorem relative_destination (base : Addr) (index next : Nat) (offset : Addr) (bound : next < 6027)
    (equal : (base+BitVec.ofNat 64 (4*index))+offset = base+BitVec.ofNat 64 (4*next)) :
    (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next := by
  have bits : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next) := by bv_omega
  rw [bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]

theorem sequential_pc (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target)
    (sourceLinear : ∀ instruction ∈ (Local.sourceOption cursor.index).toList,
      (Word.exec instruction source).machine.pc = source.machine.pc+4)
    (targetLinear : ∀ instruction ∈ (Local.targetOption cursor.index).toList,
      (Word.exec instruction target).machine.pc = target.machine.pc+4)
    (next : Nat × Nat) (_member : next ∈ cursor.row.successors) (bound : next.2 < 8985)
    (nextPC : (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2)) :
    PC run next.2 (targetStep cursor target) := by
  have currentBound := clean_index_bound cursor.index cursor.bounds.2.2
  have nextBound := clean_index_bound next.2 bound
  cases actual : Local.sourceOption cursor.index with
  | none =>
    have deleted := source_none_target cursor.index actual
    have sourceEq : (sourceStep cursor source).machine.pc = source.machine.pc := by rw [sourceStep,actual]; rfl
    rw [sourceEq,sourcePC] at nextPC
    have same := clean_pc_equal run.a.imageBase _ _ (by omega) (by omega) nextPC
    rw [targetStep,deleted]
    change target.machine.pc = _
    rw [←same]
    exact targetPC
  | some instruction =>
    have sourceEq : (sourceStep cursor source).machine.pc = source.machine.pc+4 := by
      rw [sourceStep,actual]
      exact sourceLinear instruction (by rw [actual]; simp)
    have sequential : (run.a.imageBase+BitVec.ofNat 64 (4*(SClean.Position.point cursor.index+1))) =
        run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2) := by
      rw [←nextPC,sourceEq,sourcePC]
      simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
      rfl
    have same := clean_pc_equal run.a.imageBase _ _ (by omega) (by omega) sequential
    have selected := selected_eq cursor.index instruction actual
    cases proposed : Local.targetOption cursor.index with
    | none =>
      have removed : Certificate.kept (SClean.Position.point cursor.index) = false := by
        rw [selected] at proposed
        unfold Certificate.selected at proposed
        cases kept : Certificate.kept (SClean.Position.point cursor.index) with
        | false => rfl
        | true => rw [if_pos kept] at proposed; contradiction
      have step := Sound.step _ currentBound
      rw [removed] at step
      simp only [Bool.false_eq_true,↓reduceIte,Nat.add_zero] at step
      rw [targetStep,proposed]
      change target.machine.pc = _
      rw [←same,step]
      exact targetPC
    | some other =>
      have kept := (target_candidate cursor.index other proposed).2.1
      have step := Sound.step _ currentBound
      rw [kept] at step
      simp only [↓reduceIte] at step
      rw [targetStep,proposed]
      change (Word.exec other target).machine.pc = _
      rw [targetLinear other (by rw [proposed]; simp),targetPC,←same,step]
      simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
      rfl

end STune.Split.Safety
