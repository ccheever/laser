-- @ref LLP 0049.017.011#checking-the-k-caller
import Use
import Bound

namespace Settle
open Laser.Portable Sequence
set_option maxRecDepth 8192

def provider (flag : Nat) := if word flag != 0 then Fir.provider else Elm.provider

theorem selected (flag : Nat) : matchesProvider (word flag != 0) (provider flag) := by
  unfold provider
  cases h : (word flag != 0) <;> unfold matchesProvider <;> repeat' first | rfl | constructor

theorem composed (flag : Nat) {m cap n} (xs : List Nat)
    (capacity : cap ≤ 1024) (own : owns m cap n) (size : xs.length ≤ 1024) :
    Trial.same = true ∧ matchesProvider (word flag != 0) (provider flag) ∧
    ∃ b u, b.input = xs ∧ linked (provider flag) m cap n b u ∧ agrees flag cap n m b u :=
  ⟨Trial.bound.1,selected flag,settle flag _ xs capacity own size⟩

theorem refusal (flag : Nat) :
    matchesProvider (word flag != 0) (provider flag) ∧ refuses (provider flag) ∧ bad flag :=
  ⟨selected flag,invalid _,badInputs _⟩

#print axioms selected
#print axioms composed
#print axioms refusal
end Settle
