import SClean.Split.Safety.CleanupOriginFrame

/-!
[inferred] The checked link form distinguishes calls, retained saved-LR
operations, and data instructions that preserve the current origin facts.
-- @ref LLP 0002.003#34-producers — classify actual source/target link effects before composing safety rows.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Links.proposal

inductive CleanupLinkCase (index : Nat) : Prop
  | call (offset : Addr) (actual : Position.source index = .branch true offset)
  | saved (load : Bool) (offset : Addr)
      (actual : Position.source index = .memory load .x 30 6 (.offset offset))
      (kept : Position.kept index = true)
      (target : targetOption index = some (Position.source index))
      (member : offset.toNat ∈ Links.proposal.links)
  | ordinary (source : Links.ordinary (Position.source index) = true)
      (target : ∀ instruction ∈ (targetOption index).toList, Links.ordinary instruction = true)

theorem cleanup_link_cases (index : Nat) (checked : Links.forms index = true) : CleanupLinkCase index := by
  rw [FormLogic.adapter] at checked
  unfold FormLogic.check at checked
  split at checked
  · rename_i offset actual
    exact .call offset actual
  · rename_i load offset actual
    simp only [Bool.and_eq_true,decide_eq_true_eq,List.contains_iff_mem] at checked
    refine .saved load offset actual checked.1.1.1 ?_ checked.1.2
    simp only [targetOption,checked.1.1.1,↓reduceIte,checked.1.1.2]
  · have ordinary : Links.ordinary (Position.source index) = true ∧
        (!Position.kept index || Links.ordinary (Position.target (Position.point index))) = true := by
      simpa only [Bool.and_eq_true] using checked
    apply CleanupLinkCase.ordinary ordinary.1
    intro instruction member
    unfold targetOption at member
    split at member
    · rename_i kept
      have target : Links.ordinary (Position.target (Position.point index)) = true := by
        simpa only [kept,Bool.not_true,Bool.false_or] using ordinary.2
      have same : instruction = Position.target (Position.point index) := List.mem_singleton.mp member
      rw [same]
      exact target
    · contradiction

theorem cleanup_ordinary_lookup (facts : Links.Facts) (row : Demand.Row) (instruction : Arm64.Instr)
    (kind : OrdinaryKind instruction) (ordinary : Links.ordinary instruction = true) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  cases kind with
  | pure eligible =>
    rw [LinksSound.after]
    exact SPromote.OriginMachine.pure_after facts (LinksSound.row row) instruction eligible q
  | word load destination slot actual =>
    have form := ordinary_word_form load destination slot (actual ▸ ordinary)
    rw [actual,LinksSound.after]
    exact SPromote.PrivateOrigins.ordinary_after facts (LinksSound.row row) load destination _ form.1 q

end SClean.Split.Safety
