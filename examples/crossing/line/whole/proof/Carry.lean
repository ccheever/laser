-- @ref LLP 0049.019.005#decision-experiment
import PrefixCall
namespace Line.Inline
open ArmBlock Laser.Dispatch

theorem carry (e : Env) (s : State) (bound : sum s (first.total s) ≤ 25 * 4294967295) :
    ∃ u, Runs words e 40 s 54 u ∧ u.r 16 = sum s (first.total s) :=
  exactSum e s (by decide +kernel) bound

example (e : Env) : ∃ u, Runs words e 40 ones 54 u ∧ u.r 16 = 24 :=
  carry e ones (by decide +kernel)
#print axioms carry
end Line.Inline
