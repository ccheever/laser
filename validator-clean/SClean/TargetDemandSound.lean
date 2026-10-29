import SClean.TargetDemand

/-!
[inferred] Extract checked target demand into ordinary propositions. The
literal producer arrays are opaque in these generic theorems; every row fact
is obtained from the executable Boolean checker.
-- @ref LLP 0002.003#34-producers — use certificate facts only through their checked definitions.
-/
namespace SClean.TargetDemandSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Demand.proposal

theorem entry (index : Nat) (block : BlockData.Block) (rows : Array TargetDemand.Row)
    (blockEq : BlockData.blocks[index]? = some block) (rowsEq : TargetDemand.proposal[index]? = some rows)
    (checked : TargetDemand.check index = true) :
    rows.size = block.source.size ∧ ∀ q ∈ (rows[0]?.getD default).live, q ∈ block.live := by
  unfold TargetDemand.check at checked
  rw [blockEq,rowsEq] at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  exact ⟨checked.1.1,fun q member => List.contains_iff_mem.mp (List.all_eq_true.mp checked.1.2 q member)⟩

theorem row (index : Nat) (block : BlockData.Block) (rows : Array TargetDemand.Row)
    (blockEq : BlockData.blocks[index]? = some block) (rowsEq : TargetDemand.proposal[index]? = some rows)
    (checked : TargetDemand.check index = true) (offset : Nat) (bound : offset < rows.size) :
    rows[offset].live.all (Tables.keys block).contains = true ∧ rows[offset].out.all (Tables.keys block).contains = true ∧
    TargetDemand.rowCheck (Demand.rowAt block.context (block.start+offset))
      (if offset+1 < rows.size then (rows[offset+1]?.getD default).live else block.out)
      rows[offset] (block.target[offset]?.getD none) = true := by
  unfold TargetDemand.check at checked
  rw [blockEq,rowsEq] at checked
  simp only [Bool.and_eq_true] at checked
  have result := Array.all_eq_true.mp checked.2 offset (by simpa using bound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,Bool.and_eq_true,and_assoc] using result

theorem carried_none (source : Demand.Row) (next : List Nat) (row : TargetDemand.Row)
    (checked : TargetDemand.rowCheck source next row none = true) :
    row.out = next ∧ ∀ q ∈ row.out, q ∈ row.live := by
  simp only [TargetDemand.rowCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact ⟨checked.1.1.1,fun q member => List.contains_iff_mem.mp (List.all_eq_true.mp checked.2 q member)⟩

theorem effects (source : Demand.Row) (next : List Nat) (row : TargetDemand.Row) (instruction : Arm64.Instr)
    (checked : TargetDemand.rowCheck source next row (some instruction) = true) :
    ∃ summary, Demand.effects {source with live := row.live,out := row.out} instruction = some summary ∧
      (∀ q ∈ summary.uses, q ∈ row.live) ∧ (∀ q ∈ row.out, q ∈ summary.definitions ∨ q ∈ row.live) := by
  unfold TargetDemand.rowCheck at checked
  cases actual : Demand.effects {source with live := row.live,out := row.out} instruction with
  | none => simp only [actual,Bool.and_false] at checked; contradiction
  | some summary =>
    simp only [actual,Bool.and_eq_true] at checked
    refine ⟨summary,rfl,?_,?_⟩
    · intro q member
      exact List.contains_iff_mem.mp (List.all_eq_true.mp checked.2.1.1 q member)
    · intro q member
      have included := List.all_eq_true.mp checked.2.1.2 q member
      simp only [Bool.or_eq_true,List.contains_iff_mem] at included
      exact included

#print axioms entry
#print axioms row
#print axioms effects
end SClean.TargetDemandSound
