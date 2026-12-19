-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Rank
namespace ArmBlock.Path

-- Normalise before reducing the huge constant. Keep the modulus
-- on the left while x is unknown.
def difference (x y : Nat) := 18446744073709551616+x-y

theorem rearrange (x y : Nat) :
    x+18446744073709551616-y = difference x y :=
  congrArg (fun z => z-y) (Nat.add_comm x 18446744073709551616)

theorem decrease (e pc s wide d a b) :
    exec e pc s (.sub wide d a b) = some (s.set d
      (clip wide (difference (s.r a) (X (b.get s wide))))) := by
  rw [exec,rearrange]

theorem prior (s p k) : Addr.get s p (.minus k) = X (difference p k) := by
  rw [Addr.get,rearrange]

theorem indexed (s p b k) : Addr.get s p (.index b k) = X (p+s.r b * 2^k) := rfl

#print axioms decrease
#print axioms prior
end ArmBlock.Path
