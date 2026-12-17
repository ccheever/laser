-- @ref LLP 0048.003#assessment — a proposed author's arithmetic lemma.
-- Operate on mathematical integers with floor division. Neither the
-- ABI nor the semantics of a particular instruction is assumed here.
import Std

namespace Stereo

def sample (a : Int) := -32768 ≤ a ∧ a ≤ 32767

-- A single lemma covers both lanes. Instantiate b with the opposite
-- sample for side and its mathematical negation for center. Subtract
-- directly before halving in that mode, since -(-32768) does not fit.
theorem mix (a b : Int) (ha : sample a) (hb : -32768 ≤ b ∧ b ≤ 32768) :
    let h := (a + b) / 2
    sample h ∧ sample ((a + h) / 2) ∧ (a + h) / 2 = (3 * a + b) / 4 := by
  unfold sample at *
  omega

theorem both (a b : Int) (ha : sample a) (hb : sample b) :
    (a + (a + b) / 2) / 2 = (3 * a + b) / 4 ∧
    (a + (a - b) / 2) / 2 = (3 * a - b) / 4 := by
  have plus := (mix a b ha (by unfold sample at hb; omega)).2.2
  have minus := (mix a (-b) ha (by unfold sample at hb; omega)).2.2
  omega

#print axioms both
end Stereo
