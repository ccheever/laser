-- @ref LLP 0049.017.011#forwarding-facts-through-edits
import ArmEdit
open Laser.Portable

namespace ArmBlock.Edit

-- An ordered log is still the evidence of what happened. A read of
-- one word needs only its last writer, or the incoming memory if none.
def latest (p : Nat) : Writes → Option Nat
  | [] => none
  | (q,x)::rest => (latest p rest).or (if p = q then some x else none)

theorem forward (m : Memory) (edits : Writes) (p : Nat) :
    applyWrites m edits p = (latest p edits).or (m p) := by
  induction edits generalizing m with
  | nil => rfl
  | cons pair tail ih =>
    obtain ⟨q,x⟩ := pair
    rw [applyWrites,ih,latest]
    cases latest p tail <;> by_cases h : p = q <;> simp [update,h,Option.or]

-- Combine independently summarized blocks without rescanning their
-- concatenation. The suffix has priority even for a zero-valued write.
theorem latest_append (p : Nat) (a b : Writes) :
    latest p (a++b) = (latest p b).or (latest p a) := by
  induction a with
  | nil => rw [List.nil_append,latest]; cases latest p b <;> rfl
  | cons pair tail ih =>
    obtain ⟨q,x⟩ := pair
    rw [List.cons_append,latest,latest,ih]
    cases latest p b <;> rfl

theorem readAfter (e : Env) (edits : Writes) (p : Nat) :
    (replay e edits).read p = (latest p edits).or (e.read p) :=
  forward e.read edits p

-- Resolve stores right to left. Leave unknown aliases as obligations.
macro "forward_read" : tactic => `(tactic|
  simp (disch := omega) [readAfter,latest_append,pairW,latest,Option.or,ite_eq_left,ite_eq_right])

end ArmBlock.Edit
