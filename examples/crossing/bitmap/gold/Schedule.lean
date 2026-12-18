-- @ref LLP 0049.013#application-proof — match the generated names,
-- loop state, order of additions and position of the odd row.
import Entry

namespace Laser.Machine.Caller.Pixels

abbrev finishBlock := fn0_2
abbrev oneBlock := fn0_1
abbrev state (i : Nat) (a : Word) := (i,a)
abbrev turn (f : Nat) (xs ys : List Word) :=
  fn0_3_turn1 (applyBlock portable) f xs.length xs ys
abbrev seed (_ : Word) : Word := 0

def push (w a b : Word) := byteAdd (byteAdd w (bytePop a)) (bytePop b)
def count (w : Word) := byteTotal w 8
theorem adds (w a b : Word) (k : Nat) (start : bounded w k) (safe : k + 16 < 256) :
    bounded (push w a b) (k + 16) ∧
    count (push w a b) = count w + ones 64 a + ones 64 b := by
  obtain ⟨ok, ea⟩ := combine w (bytePop a) k 8 start (pop a).1 (by omega)
  obtain ⟨ok', eb⟩ := combine _ (bytePop b) _ 8 ok (pop b).1 (by omega)
  refine ⟨ok', ?_⟩
  unfold count push
  rw [eb, ea, (pop a).2, (pop b).2]

end Laser.Machine.Caller.Pixels
