-- @ref LLP 0049.019.005#decision-experiment
import PrefixCall
namespace Line.Inline
open ArmBlock Laser.Dispatch

-- Both invocations are individually valid. The second reads the old
-- caller value in x8. For two groups of twelve unit widths, it gives
-- the first endpoint again. No incorrect native body is executed.
theorem stale (e : Env) :
    actual ≠ first.d ∧ sum ones (first.total ones) = 24 ∧
    ∃ u, Runs words e 40 ones 54 u ∧ u.r 16 = 12 := by
  obtain ⟨t,u,r,h,_,ans⟩ := pair e ones actual linked
  refine ⟨by decide +kernel,by decide +kernel,u,r,?_⟩
  rw [ans,h.kept actual (by decide +kernel)]
  decide +kernel
#print axioms stale
end Line.Inline
