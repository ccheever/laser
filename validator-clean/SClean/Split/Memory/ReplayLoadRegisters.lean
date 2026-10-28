import SClean.Split.Memory.ReplaySequential

/-!
[inferred] Loads assign one scalar register and preserve the remaining data.
-- @ref LLP 0002.003#34-producers — interpret actual loaded values before extending register equality.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem load_registers (source target : Arm64.State) (before after : Nat → Prop)
    (related : Registers before source target) (size : Arm64.Size) (destination base : Fin 31)
    (offset : Addr) (scalar : size ≠ .q)
    (value : ¬after destination.val → LoadInterpretation.value source size base offset =
      LoadInterpretation.value target size base offset)
    (carry : ∀ r : Fin 31, ¬after r.val → r ≠ destination → ¬before r.val) :
    Registers after
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source)
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) := by
  rw [Recipe.load_offset source size destination base offset scalar,
    Recipe.load_offset target size destination base offset scalar]
  exact registers_withPC _ _ after
    (assign_registers source target before after related destination _ _ value carry) _ _

theorem store_registers (source target : Arm64.State) (before after : Nat → Prop)
    (related : Registers before source target) (size : Arm64.Size) (input base : Fin 31)
    (offset : Addr) (scalar : size ≠ .q)
    (carry : ∀ r : Fin 31, ¬after r.val → ¬before r.val) :
    Registers after
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) := by
  rw [Recipe.store_offset source size input base offset scalar,
    Recipe.store_offset target size input base offset scalar]
  exact ⟨fun r member => related.data r (carry r member),related.flags,related.stack⟩

theorem load_carry (index : Nat) (bound : index < 8985) (size : Arm64.Size)
    (destination base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) :
    ∀ r : Fin 31, ¬ignored (index+1) r.val → r ≠ destination → ¬ignored index r.val := by
  by_cases near : 4994 ≤ index ∧ index ≤ 5000
  · have instruction := corridor_instruction index near.1 near.2
    rw [actual] at instruction
    have casesIndex : index=4994 ∨ index=4995 ∨ index=4996 ∨ index=4997 ∨ index=4998 ∨ index=4999 ∨ index=5000 := by omega
    rcases casesIndex with rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals first
      | contradiction
      | (have written : destination = 0 := by
           have equal : Recipe.reg destination = (0 : Arm64.Reg) := (Arm64.Instr.memory.inj instruction).2.2.1
           apply Fin.ext
           have numeric := congrArg BitVec.toNat equal
           simpa [Recipe.reg_toNat] using numeric
         intro r tracked different
         have nonzero : r.val ≠ 0 := by intro zero; exact different (Fin.ext (zero.trans (congrArg Fin.val written).symm))
         unfold ignored at *
         omega)
  · intro r tracked _
    unfold ignored at *
    omega

end SClean.Split.Memory.Replay
