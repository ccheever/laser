import SShape.Split.Memory.CallFacts
import SShape.Split.Memory.PC

-- @ref LLP 0002.003#34-producers — source-selected ordinary edges carry actual relocated control coordinates.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ordinary_next (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false) :
    (Demand.row i).next = match Certificate.source i with
      | .branch true off => [(BitVec.ofNat 64 (4*i)+off).toNat/4]
      | .branchReg .. => Demand.proposal.calls
      | word => Checker.next i word := by
  rw [(Demand.fields i bound).2]
  have exceptions : i ≠ 76 ∧ i ≠ 1844 ∧ i ≠ 3362 ∧ i ≠ 3390 ∧ i ≠ 3934 := by
    simpa only [Demand.special,decide_eq_false_iff_not,List.mem_cons,List.not_mem_nil,or_false,not_or] using normal
  simp [Demand.next,outside,exceptions.1,exceptions.2.1,exceptions.2.2.1,exceptions.2.2.2.1,exceptions.2.2.2.2]
  all_goals rfl

theorem fallthrough (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (left right : Arm64.State) (width : (Certificate.row i).width = true)
    (sourceStep : left.pc = source.machine.pc+4) (targetStep : right.pc = target.machine.pc+4)
    (actual : left.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    j = i+1 ∧ right.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) := by
  have sourceNext : run.a.imageBase+BitVec.ofNat 64 (4*(i+1)) = run.a.imageBase+BitVec.ofNat 64 (4*j) := by
    rw [←actual,sourceStep,pair.sourcePC]
    bv_omega
  have index := PC.unique run.a.imageBase (i+1) j (by omega) (by omega) sourceNext
  have growth := Sound.step i bound
  rw [width] at growth
  simp only [↓reduceIte] at growth
  refine ⟨index.symm,?_⟩
  rw [←index,growth,targetStep,pair.targetPC]
  simp only [Nat.mul_add,Nat.mul_one,BitVec.ofNat_add]
  bv_omega

theorem taken (run : Run) (i j : Nat) (nextBound : j < 4419)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (left right : Arm64.State) (off : Addr)
    (sourceStep : left.pc = source.machine.pc+off)
    (targetStep : right.pc = target.machine.pc+Certificate.displacement i off)
    (actual : left.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    right.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    (BitVec.ofNat 64 (4*i)+off).toNat/4 = j := by
  have old : (run.a.imageBase+BitVec.ofNat 64 (4*i))+off = run.a.imageBase+BitVec.ofNat 64 (4*j) := by
    rw [←pair.sourcePC,←sourceStep]
    exact actual
  have coordinate := PC.offset_coordinate run.a.imageBase i j nextBound off old
  constructor
  · rw [targetStep,pair.targetPC]
    exact PC.relative run.a.imageBase i j nextBound off old
  · rw [coordinate]
    omega

theorem internal_relocated (i : Nat) (internal : STune.Checker.internal (Certificate.source i) = true) :
    STune.Checker.internal (Checker.relocated i) = true := by
  cases word : Certificate.source i <;> simp only [word,STune.Checker.internal] at internal
  all_goals first | contradiction | (simp only [Checker.relocated,word,STune.Checker.internal])
  case adr page rd off => cases page <;> simp [Checker.relocated,word,STune.Checker.internal]

theorem internal_next (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (internal : STune.Checker.internal (Certificate.source i) = true)
    (actual : (Arm64.exec (Certificate.source i) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    (Arm64.exec (Checker.relocated i) target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    j ∈ (Demand.row i).next := by
  have left := STune.Split.Memory.PC.internal_pc _ source.machine internal
  have right := STune.Split.Memory.PC.internal_pc _ target.machine (internal_relocated i internal)
  obtain ⟨index,mapped⟩ := fallthrough run i j bound nextBound source target pair _ _
    (Demand.ordinary i bound outside normal).2.1 left right actual
  refine ⟨mapped,?_⟩
  rw [ordinary_next i bound outside normal]
  have next : i+1 < 4419 := by omega
  cases word : Certificate.source i <;> simp only [word,STune.Checker.internal] at internal
  all_goals first | contradiction | (simp [Checker.next,word,next,index])

theorem branch_next (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (link : Bool) (off : Addr) (shape : Certificate.source i = .branch link off)
    (actual : (Arm64.exec (Certificate.source i) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    (Arm64.exec (Checker.relocated i) target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    j ∈ (Demand.row i).next := by
  have left : (Arm64.exec (Certificate.source i) source.machine).pc = source.machine.pc+off := by rw [shape]; rfl
  have right : (Arm64.exec (Checker.relocated i) target.machine).pc = target.machine.pc+Certificate.displacement i off := by rw [Checker.relocated,shape]; rfl
  obtain ⟨mapped,coordinate⟩ := taken run i j nextBound source target pair _ _ off left right actual
  refine ⟨mapped,?_⟩
  rw [ordinary_next i bound outside normal,shape]
  cases link <;> simp only [Checker.next,List.mem_singleton]
  all_goals exact coordinate.symm

theorem return_next (run : Run) (i j : Nat) (bound : i < 4419) (nextBound : j < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (shape : Certificate.source i = .branchReg 30 true)
    (actual : (Arm64.exec (Certificate.source i) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    (Arm64.exec (Checker.relocated i) target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) ∧
    j ∈ (Demand.row i).next := by
  have sourceValue : source.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*j) := by
    have value := actual
    rw [shape] at value
    change source.machine.x 30 = _ at value
    exact value
  constructor
  · change (Arm64.exec (Checker.relocated i) target.machine).pc = _
    rw [Checker.relocated,shape]
    change target.machine.x 30 = _
    rw [pair.links.link.1,sourceValue,Links.code_address run j (by omega)]
  · rw [ordinary_next i bound outside normal,shape]
    rcases pair.links.link.2 with host | called
    · exact False.elim (PC.host_outside run j (by omega) (host.symm.trans sourceValue))
    · obtain ⟨caller,callerBound,⟨off,called⟩,pointer⟩ := called
      have coordinate := PC.unique run.a.imageBase (caller+1) j (by omega) (by omega) (pointer.symm.trans sourceValue)
      rw [←coordinate]
      exact Demand.call_return caller callerBound off called

end SShape.Split.Memory
