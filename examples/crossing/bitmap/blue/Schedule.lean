-- @ref LLP 0049.013#application-proof — match the generated names,
-- loop state, order of additions and position of the odd row.
import Entry

namespace Laser.Machine.Caller.Pixels

abbrev finishBlock := fn0_1
abbrev oneBlock := fn0_2
abbrev state (i : Nat) (a : Word) := (a,i)
abbrev turn (f : Nat) (xs ys : List Word) :=
  fn0_3_turn1 (applyBlock portable) f xs ys
abbrev seed (x : Word) : Word := x

def push (w a b : Word) := byteAdd w (byteAdd (bytePop a) (bytePop b))
def count (w : Word) := byteTotal w 8
theorem adds (w a b : Word) (k : Nat) (start : bounded w k) (safe : k + 16 < 256) :
    bounded (push w a b) (k + 16) ∧
    count (push w a b) = count w + ones 64 a + ones 64 b := by
  obtain ⟨ok, ea⟩ := combine _ _ 8 8 (pop a).1 (pop b).1 (by decide)
  obtain ⟨ok', eb⟩ := combine _ _ k 16 start ok safe
  refine ⟨ok', ?_⟩
  unfold count push
  rw [eb, ea, (pop a).2, (pop b).2, Nat.add_assoc]

end Laser.Machine.Caller.Pixels
