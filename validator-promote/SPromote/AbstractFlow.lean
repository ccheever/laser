import SPromote.AbstractSound

/-!
[inferred] Constant facts propagate through actual instruction execution.
This supplies the semantic guard for source-only impossible-edge pruning;
the demanded-value certificate never gets to assume an arbitrary CFG.
-- @ref LLP 0002.003#118-s4-the-route — justify each checked source constant edge against Arm64 execution.
-/
namespace SPromote.AbstractFlow
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static Abstract AbstractSound
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem empty_holds (facts : Facts) (state : Arm64.State) (empty : facts.constants = []) : Holds facts state := by
  intro register bound value found
  simp only [empty,lookup] at found
  contradiction

theorem after_value (facts : Facts) (row : Row) (instruction : Arm64.Instr)
    (state : Arm64.State) (register value : Nat) (bound : register < 31)
    (holds : Holds facts state) (summary : effects instruction = some ⟨row.uses,row.definitions⟩)
    (supported : SummarySound.NoWriteback instruction)
    (known : constantAfter facts row instruction register = some value) :
    (Arm64.exec instruction state).x ⟨register,bound⟩ = BitVec.ofNat 64 value := by
  cases folded : newConstant facts instruction with
  | none =>
    simp only [constantAfter,folded] at known
    split at known
    · contradiction
    · rename_i absent
      rw [SummarySound.register_frame instruction _ summary supported state ⟨register,bound⟩ absent]
      exact holds register bound value known
  | some pair =>
    simp only [constantAfter,folded] at known
    split at known
    · rename_i same
      have sameValue : pair.2 = value := Option.some.inj known
      have sound := new_constant_sound facts state instruction pair.1 pair.2 holds folded
      have sameRegister : (BitVec.ofNat 5 pair.1) = Recipe.reg ⟨register,bound⟩ := by
        simp only [Recipe.reg,same]
      rw [sameRegister,Recipe.read_reg] at sound
      simpa only [sameValue] using sound
    · split at known
      · contradiction
      · rename_i absent
        rw [SummarySound.register_frame instruction _ summary supported state ⟨register,bound⟩ absent]
        exact holds register bound value known

theorem checked_edge (facts : Facts) (row : Row) (instruction : Arm64.Instr)
    (state : Arm64.State) (next : Nat)
    (checked : edgeCheck facts row instruction next = true)
    (holds : Holds facts state) (summary : effects instruction = some ⟨row.uses,row.definitions⟩)
    (supported : SummarySound.NoWriteback instruction) :
    (atIndex next).reachable = true ∧ Holds (atIndex next) (Arm64.exec instruction state) := by
  simp only [edgeCheck,Bool.and_eq_true,List.all_eq_true] at checked
  refine ⟨checked.1.1.2,?_⟩
  intro register bound value known
  have member := lookup_member register value _ known
  have available := checked.2 (register,value) member
  simp only [Bool.and_eq_true,beq_iff_eq] at available
  exact after_value facts row instruction state register value bound holds summary supported available.2

#print axioms after_value
#print axioms checked_edge
end SPromote.AbstractFlow
