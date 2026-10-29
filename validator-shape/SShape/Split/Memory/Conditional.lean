import SShape.Split.Memory.Flow

-- @ref LLP 0002.003#34-producers — equal demanded flags and comparison operands preserve actual branch decisions.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem condition_flags (run : Run) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (cond : BitVec 4) (off : Addr) (shape : Certificate.source i = .branchCond cond off) :
    source.machine.flags = target.machine.flags := by
  have checked := Demand.ordinary_effects i bound outside normal
  rw [shape] at checked
  change some ([32],[]) = some ((Demand.row i).uses,(Demand.row i).defs) at checked
  have uses := (Prod.mk.inj (Option.some.inj checked)).1
  exact pair.shared.2 (Demand.uses_live i bound 32 (by rw [←uses]; simp))

theorem conditional_next (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (cond : BitVec 4) (off : Addr) (shape : Certificate.source i = .branchCond cond off)
    (actual : (Arm64.exec (Certificate.source i) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    (Arm64.exec (Checker.relocated i) target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    j ∈ (Demand.row i).next := by
  have flags := condition_flags run i bound outside normal source target pair cond off shape
  cases decision : Arm64.condition source.machine.flags cond with
  | false =>
    have left : (Arm64.exec (Certificate.source i) source.machine).pc = source.machine.pc+4 := by
      simp only [shape,Lower.exec_branchCond,decision,Bool.false_eq_true,↓reduceIte]
    have right : (Arm64.exec (Checker.relocated i) target.machine).pc = target.machine.pc+4 := by
      simp only [Checker.relocated,shape,Lower.exec_branchCond,←flags,decision,Bool.false_eq_true,↓reduceIte]
    obtain ⟨index,mapped⟩ := fallthrough run i j bound nextBound source target pair _ _
      (Demand.ordinary i bound outside normal).2.1 left right actual
    refine ⟨mapped,?_⟩
    rw [ordinary_next i bound outside normal,shape]
    simp [Checker.next,index]
  | true =>
    have left : (Arm64.exec (Certificate.source i) source.machine).pc = source.machine.pc+off := by
      simp only [shape,Lower.exec_branchCond,decision,↓reduceIte]
    have right : (Arm64.exec (Checker.relocated i) target.machine).pc = target.machine.pc+Certificate.displacement i off := by
      simp only [Checker.relocated,shape,Lower.exec_branchCond,←flags,decision,↓reduceIte]
    obtain ⟨mapped,index⟩ := taken run i j nextBound source target pair _ _ off left right actual
    refine ⟨mapped,?_⟩
    rw [ordinary_next i bound outside normal,shape]
    simp only [Checker.next,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr index.symm

theorem compare_effects : ∀ r : Reg, ∀ nz : Bool, r.toNat < 31 → r.toNat ≠ 30 →
    Demand.effects (.compareBranch .x64 nz r 0) = some ([r.toNat],[]) := by decide +kernel

theorem compare_read (run : Run) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (nz : Bool) (rt : Reg) (off : Addr) (shape : Certificate.source i = .compareBranch .x64 nz rt off) :
    source.machine.read .x64 rt = target.machine.read .x64 rt := by
  have form := (Demand.ordinary i bound outside normal).1
  rw [shape] at form
  change decide (rt.toNat < 31 ∧ rt.toNat ≠ 30) = true at form
  obtain ⟨physical,notLink⟩ := of_decide_eq_true form
  have checked := Demand.ordinary_effects i bound outside normal
  rw [shape] at checked
  have effect : Demand.effects (.compareBranch .x64 nz rt off) = some ([rt.toNat],[]) := by
    change Demand.effects (.compareBranch .x64 nz rt 0) = _
    exact compare_effects rt nz physical notLink
  rw [effect] at checked
  have uses := (Prod.mk.inj (Option.some.inj checked)).1
  have member : rt.toNat ∈ (Demand.row i).live := Demand.uses_live i bound rt.toNat (by rw [←uses]; simp)
  have actual := pair.shared.1 ⟨rt.toNat,physical⟩ member
  simpa only [Arm64.State.read,Arm64.Width.bits,Arm64.State.readX,physical,↓reduceDIte,BitVec.setWidth_eq] using actual

theorem compare_next (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (nz : Bool) (rt : Reg) (off : Addr) (shape : Certificate.source i = .compareBranch .x64 nz rt off)
    (actual : (Arm64.exec (Certificate.source i) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    (Arm64.exec (Checker.relocated i) target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    j ∈ (Demand.row i).next := by
  have reads := compare_read run i bound outside normal source target pair nz rt off shape
  cases decision : ((source.machine.read .x64 rt != 0) == nz) with
  | false =>
    have left : (Arm64.exec (Certificate.source i) source.machine).pc = source.machine.pc+4 := by
      simp only [shape,Arm64.exec,decision,Bool.false_eq_true,↓reduceIte]
    have right : (Arm64.exec (Checker.relocated i) target.machine).pc = target.machine.pc+4 := by
      simp only [Checker.relocated,shape,Arm64.exec,←reads,decision,Bool.false_eq_true,↓reduceIte]
    obtain ⟨index,mapped⟩ := fallthrough run i j bound nextBound source target pair _ _
      (Demand.ordinary i bound outside normal).2.1 left right actual
    refine ⟨mapped,?_⟩
    rw [ordinary_next i bound outside normal,shape]
    simp [Checker.next,index]
  | true =>
    have left : (Arm64.exec (Certificate.source i) source.machine).pc = source.machine.pc+off := by
      simp only [shape,Arm64.exec,decision,↓reduceIte]
    have right : (Arm64.exec (Checker.relocated i) target.machine).pc = target.machine.pc+Certificate.displacement i off := by
      simp only [Checker.relocated,shape,Arm64.exec,←reads,decision,↓reduceIte]
    obtain ⟨mapped,index⟩ := taken run i j nextBound source target pair _ _ off left right actual
    refine ⟨mapped,?_⟩
    rw [ordinary_next i bound outside normal,shape]
    simp only [Checker.next,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr index.symm

end SShape.Split.Memory
