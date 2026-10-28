import SClean.Split.Memory.ReplaySequential

/-!
[inferred] Only one source control instruction occurs in the temporary
pool-pointer corridor; it falls through to the next corridor position.
-- @ref LLP 0002.003#34-producers — derive data-register masks from literal control instructions.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem near_control (index : Nat) (near : 4994 ≤ index ∧ index ≤ 5000)
    (control : ControlRows.NonCall (Position.source index)) :
    index = 4998 ∧ Position.source index = .branch false 4 := by
  have instruction := corridor_instruction index near.1 near.2
  have casesIndex : index=4994 ∨ index=4995 ∨ index=4996 ∨ index=4997 ∨ index=4998 ∨ index=4999 ∨ index=5000 := by omega
  rcases casesIndex with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals rw [instruction] at control
  all_goals cases control
  exact ⟨rfl,instruction⟩

theorem noncall_carry (leftBase : Addr) (index next : Nat) (source : Arm64.State)
    (bound : index < 8985) (nextBound : next < 8985)
    (pc : source.pc = leftBase+BitVec.ofNat 64 (4*index))
    (control : ControlRows.NonCall (Position.source index))
    (destination : (Arm64.exec (Position.source index) source).pc = leftBase+BitVec.ofNat 64 (4*next)) :
    ∀ r : Fin 31, ¬ignored next r.val → ¬ignored index r.val := by
  by_cases near : 4994 ≤ index ∧ index ≤ 5000
  · obtain ⟨rfl,instruction⟩ := near_control index near control
    rw [instruction] at destination
    have nextEq := sequential_index leftBase 4998 next source (by decide) nextBound pc destination
    subst next
    intro r tracked
    unfold ignored at *
    omega
  · intro r tracked
    unfold ignored at *
    omega

theorem control_readX (a : EntryInput) (leftBase rightBase host : Addr) (index : Nat)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host index source target)
    (notNear : ¬(4994 ≤ index ∧ index ≤ 5000)) (register : Arm64.Reg) (notLink : register ≠ 30) :
    source.machine.readX register = target.machine.readX register := by
  by_cases physical : register.toNat < 31
  · let r : Fin 31 := ⟨register.toNat,physical⟩
    have actual : register = Recipe.reg r := SPromote.PrivateForm.register register physical
    have ordinary : r.val ≠ 30 := by
      intro same
      apply notLink
      apply BitVec.eq_of_toNat_eq
      simpa only [show (30 : Arm64.Reg).toNat = 30 from rfl] using same
    rw [actual,Recipe.read_reg,Recipe.read_reg]
    exact related.registers.data r (by unfold ignored; omega)
  · have zero : register.toNat = 31 := by have := register.isLt; omega
    simp [Arm64.State.readX,zero]

end SClean.Split.Memory.Replay
