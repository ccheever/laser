-- @ref LLP 0049.017.014#chunk-contracts
import Quad

namespace FoldMask
open Wide Masks

def word (a : Q) := moveD (shrink a)

theorem binary (v : Q) : BooleanLanes (colors .delegate v) := by
  intro i
  exact (byte .delegate (v i)).1

theorem combine {v u : Q} (left : BooleanLanes v) (right : BooleanLanes u) :
    BooleanLanes (Wide.zip .union v u) := by
  intro i
  rcases left i with x|x <;> rcases right i with y|y <;>
    simp only [Wide.zip,lane,x,y] <;> decide

theorem either {v u : Q} (left : BooleanLanes v) (right : BooleanLanes u) :
    word (Wide.zip .union v u) = 0 ↔ word v = 0 ∧ word u = 0 := by
  unfold word
  rw [clear (combine left right), clear left, clear right]
  have one (i : Fin 16) : Wide.zip .union v u i = 0 ↔ v i = 0 ∧ u i = 0 := by
    rcases left i with x|x <;> rcases right i with y|y <;>
      simp only [Wide.zip,lane,x,y] <;> decide
  simp only [one,forall_and]

theorem four (t : Bank)
    (a : BooleanLanes (t.q 0)) (b : BooleanLanes (t.q 1))
    (c : BooleanLanes (t.q 2)) (d : BooleanLanes (t.q 3)) :
    moveD ((Quad.reduce t).q 7) = 0 ↔
      word (t.q 0) = 0 ∧ word (t.q 1) = 0 ∧ word (t.q 2) = 0 ∧ word (t.q 3) = 0 := by
  change word (Wide.zip .union (Wide.zip .union (t.q 0) (t.q 1))
    (Wide.zip .union (t.q 2) (t.q 3))) = 0 ↔ _
  rw [either (combine a b) (combine c d),either a b,either c d,and_assoc]

end FoldMask
