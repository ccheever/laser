import SDscan.Split.InlineIdent.Origins.PrefixNext
import SDscan.Split.InlineIdent.Origins.IncomingFacts

/-! [inferred] Actual shaped prefixes satisfy the checked descriptor and cursor invariants.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — read entry facts only after interpreting the complete actual prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_path_aux (old : SShape.Run) (instructions : List Instr) :
    ∀ head, old.shaped = head++instructions →
      OriginPrefix old.a (old.target.machine.x 30) (Word.execute head old.target) →
      OriginPath old.a (old.target.machine.x 30) instructions (Word.execute head old.target) := by
  induction instructions with
  | nil => intros; trivial
  | cons instruction remaining ih =>
    intro head split before
    refine ⟨before,?_⟩
    cases remaining with
    | nil => trivial
    | cons next rest =>
      have after := origin_prefix_next old head instruction next rest split before
      have splitNext : old.shaped = (head++[instruction])++next::rest := by
        simpa only [List.append_assoc,List.singleton_append] using split
      have result := ih (head++[instruction]) splitNext after
      simpa only [Word.execute_append,Word.execute] using result

theorem origin_path (old : SShape.Run) : OriginPath old.a (old.target.machine.x 30) old.shaped old.target :=
  origin_path_aux old old.shaped [] rfl (origin_prefix_initial old)

theorem origin_actual_prefix (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail) :
    OriginPrefix old.a (old.target.machine.x 30) (Word.execute head old.target) := by
  have path := origin_path old
  rw [split] at path
  exact origin_path_prefix old.a (old.target.machine.x 30) head tail instruction old.target path

#print axioms origin_actual_prefix
end SDscan.Split.InlineIdent
