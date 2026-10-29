import STune.Split.Memory.Metadata
import STune.Sound

/-!
[inferred] Extract constructor and dependency facts from checked Booleans.
No statement here assumes that a shared load name denotes equal memory.
-- @ref LLP 0002.003#34-producers — expose the checked operand and access forms to the semantic rules.
-/
namespace STune.Split.Memory.MetadataSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem access (index : Nat) (bound : index < 6027) : Checker.accessShape index = true := by
  have all := Sound.checked index bound
  simp_all only [Checker.check,Bool.and_eq_true]

theorem control (index : Nat) (bound : index < 6027) : Checker.control index = true := by
  have all := Sound.checked index bound
  simp_all only [Checker.check,Bool.and_eq_true]

theorem source (index : Nat) (checked : Metadata.forms index = true) :
    Metadata.sourceForm (Certificate.source index) = true := by
  unfold Metadata.forms at checked
  dsimp only at checked
  simp only [Bool.and_eq_true] at checked
  exact checked.1

theorem source_memory (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (checked : Metadata.sourceForm (.memory load size rt rn (.offset offset)) = true) :
    size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31 ∧ rn.toNat ≠ 30 ∧
    (rn = 6 → size = .x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 ∧
      (rt.toNat = 30 ↔ offset.toNat ∈ SClean.Links.proposal.links)) ∧
    (rn ≠ 6 → rt.toNat ≠ 30) := by
  by_cases frame : rn = 6
  · subst rn
    change decide (size = .x ∧ rt.toNat < 31 ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 ∧
      (rt.toNat = 30 ↔ offset.toNat ∈ SClean.Links.proposal.links)) = true at checked
    have facts := of_decide_eq_true checked
    refine ⟨?_,facts.2.1,by decide,by decide,fun _ => ⟨facts.1,facts.2.2⟩,fun absent => False.elim (absent rfl)⟩
    rw [facts.1]
    decide
  · rw [Metadata.sourceForm.eq_2 load size rt rn offset frame] at checked
    change (decide (size ≠ .q) && decide (rt.toNat < 31 ∧ rt.toNat ≠ 30) &&
      decide (rn.toNat < 31 ∧ rn.toNat ≠ 30)) = true at checked
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    exact ⟨checked.1.1,checked.1.2.1,checked.2.1,checked.2.2,fun equal => False.elim (frame equal),fun _ => checked.1.2.2⟩

theorem target_memory (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (checked : Metadata.targetForm (.memory load size rt rn mode) = true) :
    size ≠ .q ∧ rt.toNat < 31 ∧ rt.toNat ≠ 30 ∧ rn.toNat < 31 ∧ rn.toNat ≠ 30 ∧ plain mode ∧
    (∀ r extension amount, mode = .reg r extension amount → r.toNat ≠ 30) := by
  cases mode with
  | offset offset =>
    change (decide (size ≠ .q) && decide (rt.toNat < 31 ∧ rt.toNat ≠ 30) &&
      (decide (rn.toNat < 31 ∧ rn.toNat ≠ 30) && true)) = true at checked
    simp only [Bool.and_eq_true,Bool.and_true,decide_eq_true_eq] at checked
    exact ⟨checked.1.1,checked.1.2.1,checked.1.2.2,checked.2.1,checked.2.2,trivial,by intros; contradiction⟩
  | pre offset | post offset =>
    change (_ && (_ && false)) = true at checked
    simp only [Bool.and_false,Bool.false_eq_true] at checked
  | reg r extension amount =>
    cases extension <;> first
      | (change (_ && (_ && false)) = true at checked; simp only [Bool.and_false,Bool.false_eq_true] at checked)
      | skip
    change (decide (size ≠ .q) && decide (rt.toNat < 31 ∧ rt.toNat ≠ 30) &&
      (decide (rn.toNat < 31 ∧ rn.toNat ≠ 30) && decide (r.toNat < 31 ∧ r.toNat ≠ 30))) = true at checked
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    refine ⟨checked.1.1,checked.1.2.1,checked.1.2.2,checked.2.1.1,checked.2.1.2,trivial,?_⟩
    intro register extension shift equal
    cases equal
    exact checked.2.2.2

theorem scalar (instruction : Instr) (checked : Metadata.scalar instruction = true) :
    ∃ summary, SPromote.Static.effects instruction = some summary ∧
      (∀ q ∈ summary.uses, ScalarMeaning.Data q) ∧
      (∀ q ∈ summary.definitions, q ≠ 6 ∧ q ≠ 30 ∧ q ≠ 33) := by
  unfold Metadata.scalar at checked
  cases found : SPromote.Static.effects instruction with
  | none => simp only [found] at checked; contradiction
  | some summary =>
    simp only [found,Bool.and_eq_true] at checked
    exact ⟨summary,rfl,fun q member => of_decide_eq_true (List.all_eq_true.mp checked.1.2 q member),
      fun q member => of_decide_eq_true (List.all_eq_true.mp checked.2 q member)⟩

#print axioms access
#print axioms source_memory
#print axioms target_memory
end STune.Split.Memory.MetadataSound
