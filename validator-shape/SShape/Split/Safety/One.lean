import SShape.Split.Safety.ControlRows
import SShape.Split.Safety.MemoryHeap

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — package one ordinary actual instruction step and its future live relation.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

structure One (run : Run) (i : Nat) (source target : FragmentV1Machine.State) : Prop where
  safe : ∀ event ∈ Lower.accesses (Checker.relocated i) target.machine, AccessAllowed target event
  heap : Heap run (Word.exec (Certificate.source i) source) (Word.exec (Checker.relocated i) target)
  next : ∀ j, j < 4419 →
    (Word.exec (Certificate.source i) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j) →
    j ∈ Local.next i ∧ Related run j (Word.exec (Certificate.source i) source) (Word.exec (Checker.relocated i) target)

theorem sequential_next (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (nextBound : j < 4419) (normal : Normal i) (related : Related run i source target)
    (sourceSeq : Recipe.sequential (Certificate.source i) = true)
    (targetSeq : Recipe.sequential (Checker.relocated i) = true)
    (pc : (Word.exec (Certificate.source i) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    j ∈ Local.next i ∧
      (Word.exec (Checker.relocated i) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) := by
  have sourcePC : (run.a.imageBase+BitVec.ofNat 64 (4*i))+4 = run.a.imageBase+BitVec.ofNat 64 (4*j) := by
    change (Arm64.exec (Certificate.source i) source.machine).pc = _ at pc
    rw [Recipe.sequential_pc _ _ sourceSeq,related.sourcePC] at pc
    exact pc
  have index := sequential_index run.a.imageBase i j bound nextBound sourcePC
  refine ⟨?_,?_⟩
  · generalize actual : Certificate.source i = instruction at sourceSeq ⊢
    cases instruction <;> simp only [Recipe.sequential] at sourceSeq <;> first | contradiction | skip
    all_goals simp only [Local.next,actual,if_pos (show i+1 < 4419 by omega),List.mem_singleton,index]
  · change (Arm64.exec (Checker.relocated i) target.machine).pc = _
    rw [Recipe.sequential_pc _ _ targetSeq,related.targetPC]
    exact normal_sequential_pc run.a.imageBase i j bound nextBound normal sourcePC

theorem one_control (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (control : controlOnly (Certificate.source i) = true) : One run i source target := by
  have heap := control_heap run i source target bound normal related control
  refine ⟨?_,heap,?_⟩
  · intro event member
    generalize actual : Certificate.source i = instruction at control member
    simp only [Checker.relocated,actual] at member
    cases instruction <;> simp only [controlOnly] at control <;> first | contradiction | (simp [Lower.accesses] at member)
  · intro j nextBound pc
    have next := control_next run i j source target bound nextBound normal related control pc
    refine ⟨next.1,heap,?_,pc,next.2⟩
    exact control_values run i j source target bound next.1 related control

end SShape.Split.Safety
