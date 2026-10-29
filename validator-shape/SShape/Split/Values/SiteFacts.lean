import SShape.Split.Values.Checks

/-!
[inferred] Expose only the finite certificate fields used by the actual
execution induction, keeping image reduction out of generic case splits.
-- @ref LLP 0002.003#34-producers — transport checked data into local proof obligations.
-/
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] demands Certificate.proposal

structure SiteFacts (index : Nat) : Prop where
  effects : hardwareEffects (Certificate.source index) = some ((demand index).uses,(demand index).defs)
  form : STune.Split.Values.instructionForm (Certificate.source index) = true
  locations : ∀ q ∈ (demand index).live, q < 33
  uses : ∀ q ∈ (demand index).uses, q ∈ (demand index).live
  bounds : ∀ next ∈ (demand index).next, next < 4419
  edges : (match Certificate.source index with
    | .branchReg .. => true | instruction => decide ((demand index).next = directNext index instruction)) = true
  carried : (if (demand index).next.isEmpty then Checker.subset (exitLive.filter (fun q => q ∉ (demand index).defs)) (demand index).live
    else (demand index).next.all (fun j => Checker.subset ((demand j).live.filter (fun q => q ∉ (demand index).defs)) (demand index).live)) = true
  ordinary : special index = false → (Certificate.row index).width = true ∧ Certificate.emitted index = [Checker.relocated index]

theorem site_facts (index : Nat) (bound : index < 4419) : SiteFacts index := by
  have checked := site_checked index bound
  simp only [siteCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  rcases checked with ⟨⟨⟨⟨⟨⟨⟨effects,form⟩,locations⟩,uses⟩,bounds⟩,edges⟩,carried⟩,ordinary⟩
  refine ⟨effects,form,?_,?_,?_,edges,carried,?_⟩
  · intro q member
    exact of_decide_eq_true (List.all_eq_true.mp locations q member)
  · intro q member
    exact List.contains_iff_mem.mp (List.all_eq_true.mp uses q member)
  · intro next member
    exact of_decide_eq_true (List.all_eq_true.mp bounds next member)
  · intro notSpecial
    rw [notSpecial] at ordinary
    simpa only [Bool.false_eq_true,↓reduceIte,decide_eq_true_eq] using ordinary

theorem SiteFacts.carry {index : Nat} (facts : SiteFacts index) (next : Nat) (member : next ∈ (demand index).next)
    (q : Nat) (needed : q ∈ (demand next).live) (unwritten : q ∉ (demand index).defs) : q ∈ (demand index).live := by
  have nonempty : (demand index).next.isEmpty = false := List.isEmpty_eq_false_iff.mpr (List.ne_nil_of_mem member)
  have checked := facts.carried
  rw [nonempty] at checked
  exact List.contains_iff_mem.mp (List.all_eq_true.mp (List.all_eq_true.mp checked next member) q
    (List.mem_filter.mpr ⟨needed,decide_eq_true unwritten⟩))

theorem SiteFacts.exit_carry {index : Nat} (facts : SiteFacts index) (empty : (demand index).next = [])
    (q : Nat) (needed : q ∈ exitLive) (unwritten : q ∉ (demand index).defs) : q ∈ (demand index).live := by
  have checked := facts.carried
  rw [empty] at checked
  exact List.contains_iff_mem.mp (List.all_eq_true.mp checked q (List.mem_filter.mpr ⟨needed,decide_eq_true unwritten⟩))

end SShape.Split.Values
