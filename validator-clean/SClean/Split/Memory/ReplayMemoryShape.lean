import SClean.Split.Memory.ReplayPrefix

/-!
[inferred] Extract the exceptional pool load and the non-LR address bases
from the independently checked source-instruction classifier.
-- @ref LLP 0002.003#34-producers — make finite memory shape facts usable at actual prefixes.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem memory_pool_form (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (actual : Position.source 4996 = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) :
    load = true ∧ size = .b ∧ input = 0 ∧ base = 0 ∧ offset = 0 := by
  have instruction : Position.source 4996 = .memory true .b 0 0 (.offset 0) :=
    corridor_instruction 4996 (by decide) (by decide)
  rw [actual] at instruction
  obtain ⟨loadEq,sizeEq,inputEq,baseEq,offsetEq⟩ := Arm64.Instr.memory.inj instruction
  refine ⟨loadEq,sizeEq,?_,?_,Arm64.Address.offset.inj offsetEq⟩
  · apply Fin.ext
    simpa [Recipe.reg_toNat] using congrArg BitVec.toNat inputEq
  · apply Fin.ext
    simpa [Recipe.reg_toNat] using congrArg BitVec.toNat baseEq

theorem memory_base_not_link (index : Nat) (bound : index < 8985)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) :
    base.val ≠ 30 := by
  by_cases pool : index = 4996
  · subst index
    have baseEq := (memory_pool_form load size input base offset actual).2.2.2.1
    rw [baseEq]
    decide
  · have notNear : ¬(4994 ≤ index ∧ index ≤ 5000) := fun near => pool
      (memory_near index near load size (Recipe.reg input) (Recipe.reg base) offset actual)
    have checked := form_checked index bound
    simp only [form] at checked
    rw [if_neg notNear,actual] at checked
    have physical : Recipe.reg base ≠ 30 := of_decide_eq_true checked
    intro same
    apply physical
    apply BitVec.eq_of_toNat_eq
    simpa only [Recipe.reg_toNat,show (30 : Arm64.Reg).toNat = 30 from rfl] using same

#print axioms memory_pool_form
#print axioms memory_base_not_link
end SClean.Split.Memory.Replay
