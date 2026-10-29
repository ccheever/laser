import SClean.Split.Safety.TwinStep

/-!
[inferred] Intersect actual permissions at the common numerical accesses of
two admitted source placements. Only the canonical pool load is excluded.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover the caller-region witness rather than guessing permission from an address.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem control_accesses_empty (instruction : Arm64.Instr)
    (eligible : RegisterControl.supported instruction = true) (state : Arm64.State) : Lower.accesses instruction state = [] := by
  cases instruction <;> first | rfl | contradiction

theorem pure_accesses_empty (instruction : Arm64.Instr)
    (eligible : SPromote.PureSound.supported instruction = true) (state : Arm64.State) : Lower.accesses instruction state = [] := by
  cases instruction <;> first | rfl | contradiction

theorem twin_access_range (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985) (notPool : index ≠ 4996)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (Position.source index) other.machine, AccessAllowed other event) :
    ∀ event ∈ Lower.accesses (Position.source index) source.machine, FixedRange run.a event := by
  intro event member
  by_cases atAdr : index = 4994
  · subst index
    have actual : Position.source 4994 = .adr false 1 15964 := by decide +kernel
    rw [actual] at member
    contradiction
  by_cases atAdd : index = 4995
  · subst index
    have actual : Position.source 4995 = Recipe.add 0 1 0 := by decide +kernel
    rw [actual] at member
    contradiction
  have ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996) := by omega
  have form := twin_instruction_form index bound _ rfl ordinary
  cases twin_kind index (Position.source index) form with
  | call offset actual => rw [actual] at member; contradiction
  | control eligible => rw [control_accesses_empty _ eligible source.machine] at member; contradiction
  | pure eligible _ _ => rw [pure_accesses_empty _ eligible source.machine] at member; contradiction
  | memory load size rt rn offset actual =>
    have sourceForm := source_origin_form index bound
    rw [actual] at sourceForm form
    simp only [sourceOriginForm,Bool.and_eq_true,decide_eq_true_eq] at sourceForm
    obtain ⟨_,⟨rtBound,rnBound,_⟩,_⟩ := sourceForm
    let input : Fin 31 := ⟨rt.toNat,rtBound⟩
    let base : Fin 31 := ⟨rn.toNat,rnBound⟩
    have rtEq := SPromote.PrivateForm.register rt rtBound
    have rnEq := SPromote.PrivateForm.register rn rnBound
    have noLink := twin_address_form index bound
    rw [actual] at noLink
    have baseNotLink : base.val ≠ 30 := of_decide_eq_true noLink
    have notTemporary : poolTemporary index = false := by simpa only [twinInstructionForm,Bool.not_eq_true'] using form
    have address := twin_physical run index source other related notTemporary notPool base baseNotLink
    rw [actual,rtEq,rnEq,SPromote.MemoryResources.accesses,List.mem_singleton] at member
    subst event
    have left := sourceSafe _ (by rw [actual,rtEq,rnEq,SPromote.MemoryResources.accesses]; exact List.mem_cons_self)
    have right := otherSafe _ (by rw [actual,rtEq,rnEq,SPromote.MemoryResources.accesses]; exact List.mem_cons_self)
    rw [←address] at right
    exact twin_common_range run index source other related _ (by change 0 < size.bytes; cases size <;> decide) left right

end SClean.Split.Safety
