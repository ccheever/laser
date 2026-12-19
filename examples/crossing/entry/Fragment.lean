-- @ref LLP 0049.017.011#reusing-a-loop-before-linking
import Path

namespace ArmBlock.Fragment

-- Keep PC numbering and the instruction at the exit cut. An omitted
-- prefix cannot execute, even if a branch goes backwards into it.
def hole : Nat := 4294967296

def slice (ws : Words) (first last : Nat) : Words :=
  List.replicate first hole ++ (ws.take (last+1)).drop first

def fits : Words → Words → Bool
  | [], _ => true
  | _::_, [] => false
  | x::xs, y::ys => (x == hole || x == y) && fits xs ys

variable {part image : Words}

theorem present (matchWords : fits part image = true) {i x : Nat}
    (h : part[i]? = some x) : x = hole ∨ image[i]? = some x := by
  induction part generalizing i image with
  | nil => simp at h
  | cons a rest ih =>
    cases image with
    | nil => contradiction
    | cons b more =>
      simp only [fits,Bool.and_eq_true,Bool.or_eq_true,beq_iff_eq] at matchWords
      cases i with
      | zero =>
        simp only [List.getElem?_cons_zero,Option.some.injEq] at h ⊢
        rw [← h,eq_comm (a:=b)]
        exact matchWords.1
      | succ j => exact ih matchWords.2 (i:=j) h

theorem found (matchWords : fits part image = true) {pc op}
    (h : fetch part pc = some op) : fetch image pc = some op := by
  unfold fetch at *
  cases cell : part[pc]? with
  | none => simp [cell] at h
  | some x =>
    rw [cell] at h
    rcases present matchWords cell with rfl | same
    · have masked : decode pc hole = none := by rfl
      simp [masked] at h
    · rwa [same]

theorem runs (ok : fits part image = true) {e pc s w k t}
    (run : Edit.Runs part e pc s w k t) : Edit.Runs image e pc s w k t := by
  induction run with
  | same => exact .same
  | plain f n _ ih => exact .plain (found ok f) n ih
  | store f r g a l _ ih => exact .store (found ok f) r g a l ih
  | storeW f r g a l _ ih => exact .storeW (found ok f) r g a l ih
  | storeAt f r g d a l _ ih => exact .storeAt (found ok f) r g d a l ih
  | storePost f r a l _ ih => exact .storePost (found ok f) r a l ih

-- Both the execution and the exit classification transfer. Nothing
-- follows about the behavior of a new preamble or continuation.
theorem install (ok : fits part image = true) {cuts e pc s post}
    (reached : Path.Reaches part cuts e pc s post) :
    Path.Reaches image cuts e pc s post := by
  obtain ⟨exit,t,w,checked,run,last⟩ := reached
  refine ⟨exit,t,w,?_,runs ok run,last⟩
  cases exit with
  | ret => exact found ok checked
  | cut =>
    obtain ⟨atCut,op,h,nr⟩ := checked
    exact ⟨atCut,op,found ok h,nr⟩

end ArmBlock.Fragment
