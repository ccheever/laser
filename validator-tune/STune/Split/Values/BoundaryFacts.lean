import STune.Split.Values.Certified
import STune.Split.Values.Boundary
import STune.Split.Values.Machine

/-!
[inferred] Finite boundary checks supply the precise demands and entry claims
used when the actual trace enters its next block.
-- @ref LLP 0002.003#34-producers — expose successful block boundary obligations.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.proposal Certificate.source Certificate.selected common nexts

theorem needed_equal (block : Certificate.Block) (values : Symbolic.Pair)
    (checked : checkedBoundary block values = true) :
    ∀ q ∈ exitNeeded block, values.source q = values.target q := by
  simp only [checkedBoundary,Bool.and_eq_true] at checked
  intro q member
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.2 q member)

theorem stack_equal (block : Certificate.Block) (values : Symbolic.Pair)
    (checked : checkedBoundary block values = true) : values.source 33 = values.target 33 :=
  needed_equal block values checked 33 (by exact List.mem_cons_self)

theorem successor_needed (block : Certificate.Block) (index : Nat)
    (member : index ∈ actualNext (block.stop-1)) (q : Nat) (demanded : q ∈ common index) : q ∈ exitNeeded block := by
  unfold exitNeeded
  apply List.mem_cons_of_mem
  have nonempty : (actualNext (block.stop-1)).isEmpty = false := by
    cases values : actualNext (block.stop-1) with
    | nil => rw [values] at member; contradiction
    | cons first rest => rfl
  rw [nonempty]
  exact List.mem_flatMap.mpr ⟨index,member,demanded⟩

theorem successor_checked (block : Certificate.Block) (values : Symbolic.Pair)
    (checked : checkedBoundary block values = true) (index : Nat) (member : index ∈ actualNext (block.stop-1)) :
    ∃ next, Certificate.proposal.blocks.find? (fun b => b.start == index) = some next ∧
      Symbolic.incomingCheck next values = true ∧ booleanClaims next values = true ∧ incomingSafe next values = true := by
  simp only [checkedBoundary,Bool.and_eq_true] at checked
  have incoming := checked.1.1
  simp only [boundaryCheck,Bool.and_eq_true] at incoming
  have claims := List.all_eq_true.mp incoming.2 index member
  have safe := List.all_eq_true.mp checked.2 index member
  cases found : Certificate.proposal.blocks.find? (fun b => b.start == index) with
  | none => rw [found] at claims; contradiction
  | some next =>
    rw [found] at claims safe
    simp only [Bool.and_eq_true] at claims
    exact ⟨next,rfl,claims.1,claims.2,safe⟩

theorem successor_entry (block : Certificate.Block) (values : Symbolic.Pair)
    (checked : checkedBoundary block values = true) (index : Nat) (member : index ∈ actualNext (block.stop-1))
    (base : Addr) (source target : Arm64.State) (meaning : Meaning base values source target) :
    ∃ number next, Certified number next ∧ next.start = index ∧ EntryInvariant next source target := by
  obtain ⟨next,found,incoming,booleans,safe⟩ := successor_checked block values checked index member
  have nextMember := Array.mem_of_find?_eq_some found
  have starts : next.start = index := by simpa only [beq_iff_eq] using Array.find?_some found
  obtain ⟨number,certificate⟩ := certified_member next nextMember
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  refine ⟨number,next,certificate,starts,?_⟩
  exact restart next values environment source target left right certificate.claims certificate.locations
    (fun q member => common_ordinary next.start q member)
    (fun q demand => needed_equal block values checked q (successor_needed block index member q (by rw [←starts]; exact demand)))
    (stack_equal block values checked) incoming booleans safe

#print axioms successor_entry
end STune.Split.Values
