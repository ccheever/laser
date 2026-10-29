import SClean.Demand
import SClean.DataDemand

/-!
[inferred] Source demands expose actual instruction effects, reads and carries.
The producer's lists have meaning only after the Boolean row checker proves
these equalities and memberships in the kernel.
-- @ref LLP 0002.003#34-producers — consume source liveness through typed checked facts.
-/
namespace SClean.DemandSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal

structure CheckedEffects (row : Demand.Row) (instruction : Arm64.Instr) : Prop where
  effect : Demand.effects row instruction = some ⟨row.uses,row.definitions⟩
  uses : ∀ q ∈ row.uses, q ∈ row.live
  carry : ∀ q ∈ row.out, q ∈ row.definitions ∨ q ∈ row.live

structure Valid (row : Demand.Row) (instruction : Arm64.Instr) : Prop where
  effect : Demand.effects row instruction = some ⟨row.uses,row.definitions⟩
  uses : ∀ q ∈ row.uses, q ∈ row.live
  carry : ∀ q ∈ row.out, q ∈ row.definitions ∨ q ∈ row.live
  successors : row.successors = Demand.successors row instruction
  edges : ∀ next ∈ row.successors, Demand.valid next.1 next.2 = true ∧
    ∀ q ∈ (Demand.rowAt next.1 next.2).live, q ∈ row.out

theorem valid (row : Demand.Row) (instruction : Arm64.Instr) (checked : Demand.rowCheck row instruction = true) : Valid row instruction := by
  simp only [Demand.rowCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  rcases checked with ⟨⟨⟨⟨⟨⟨_valid,effect⟩,uses⟩,carry⟩,successors⟩,edges⟩,_terminal⟩
  refine ⟨effect,?_,?_,successors,?_⟩
  · intro q member
    exact List.contains_iff_mem.mp (List.all_eq_true.mp uses q member)
  · intro q member
    have found := List.all_eq_true.mp carry q member
    simpa only [Bool.or_eq_true,List.contains_iff_mem] using found
  · intro next member
    have found := List.all_eq_true.mp edges next member
    simp only [Bool.and_eq_true] at found
    exact ⟨found.1,fun q present => List.contains_iff_mem.mp (List.all_eq_true.mp found.2 q present)⟩

theorem Valid.checked {row : Demand.Row} {instruction : Arm64.Instr} (valid : Valid row instruction) : CheckedEffects row instruction :=
  ⟨valid.effect,valid.uses,valid.carry⟩

theorem data (row : Demand.Row) (checked : row.out.all DataDemand.data = true) (q : Nat) (member : q ∈ row.out) :
    q ≠ 30 ∧ (100000 ≤ q → q-100000 ∉ Links.proposal.links) := by
  have found := List.all_eq_true.mp checked q member
  exact ⟨DataDemand.no_lr q found,DataDemand.no_link q found⟩

#print axioms valid
end SClean.DemandSound
