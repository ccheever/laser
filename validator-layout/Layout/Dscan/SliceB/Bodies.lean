import Layout.Dscan.Slices

/-! [inferred] Extra exports for consumers replaying a retained body word.
These strengthen the handoff outside the frozen slice bundle.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — carry decoded body words and their local instruction checks into replay.
-/
namespace Layout.Dscan.SliceB
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem body_word_facts {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (k : Nat) (inside : k+1 < b.words) :
    ∃ i, oldWords[b.oldStart+k]?.bind decode = some i ∧
      instruction c.map oldWords c.words (b.oldStart+k) (b.newStart+k) = true ∧
      (match i with
      | .adr false .. | .literal .. => True
      | _ => ordinary i = true) := by
  have localCheck := facts.checked
  unfold Layout.block at localCheck
  have bodyCheck := (Bool.and_eq_true_iff.mp localCheck).1
  unfold body at bodyCheck
  have h := List.all_eq_true.mp bodyCheck k (List.mem_range.mpr (by omega))
  cases hd : oldWords[b.oldStart+k]?.bind decode with
  | none => simp only [hd,Bool.false_eq_true] at h
  | some i =>
    refine ⟨i,rfl,?_⟩
    rw [hd] at h
    cases i
    case adr page rd off =>
      cases page
      · exact ⟨h,trivial⟩
      · exact ⟨(Bool.and_eq_true_iff.mp h).2,(Bool.and_eq_true_iff.mp h).1⟩
    case literal vector rt off => exact ⟨h,trivial⟩
    all_goals exact ⟨(Bool.and_eq_true_iff.mp h).2,(Bool.and_eq_true_iff.mp h).1⟩

theorem body_instruction {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (k : Nat) (inside : k+1 < b.words) :
    instruction c.map oldWords c.words (b.oldStart+k) (b.newStart+k) = true := by
  obtain ⟨_,_,checked,_⟩ := body_word_facts facts k inside
  exact checked

#print axioms body_word_facts
end Layout.Dscan.SliceB
