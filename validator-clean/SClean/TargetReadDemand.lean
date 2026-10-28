import SClean.TargetDemandSound

/-!
[inferred] A target-live retained indirect load must also have a source-live
result. This is an explicit condition in the checked target-demand proposal;
expose it for the borrowed-read semantic rule rather than assuming it.
-- @ref LLP 0002.003#34-producers — discharge source read demand from actual checked target rows.
-/
namespace SClean.TargetReadDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_result (source : Demand.Row) (next : List Nat) (row : TargetDemand.Row)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (nonframe : base.val ≠ 6)
    (checked : TargetDemand.rowCheck source next row
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) = true)
    (demanded : destination.val ∈ row.out) : destination.val ∈ source.out := by
  unfold TargetDemand.rowCheck at checked
  cases effects : Demand.effects {source with live := row.live,out := row.out}
      (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) with
  | none => simp only [effects,Bool.and_false] at checked; contradiction
  | some effect =>
    simp only [effects,Bool.and_eq_true] at checked
    have guard := checked.2.2
    have different : Recipe.reg base ≠ (6 : Arm64.Reg) := by
      intro equal
      have numeric := congrArg BitVec.toNat equal
      rw [Recipe.reg_toNat] at numeric
      exact nonframe numeric
    have notFrame : (Recipe.reg base == (6 : Arm64.Reg)) = false := by
      apply Bool.eq_false_iff.mpr
      intro equal
      exact different (beq_iff_eq.mp equal)
    have present : source.out.contains destination.val = true := by
      simpa only [notFrame,Recipe.reg_toNat,List.contains_iff_mem.mpr demanded,
        Bool.not_true,Bool.false_or] using guard
    exact List.contains_iff_mem.mp present

#print axioms source_result
end SClean.TargetReadDemand
