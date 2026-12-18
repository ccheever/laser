-- @ref LLP 0049.019.005#reach-the-producer-on-every-path
import Gate
import Mask
namespace Line.Mask
open ArmBlock Laser.Dispatch Laser.Portable

-- Any transition from the outside into the interior must leave
-- setup. Paths skipping the loop to Lsmall need no mask.
def side : Live.Phase := fun pc => if pc ≤ setup ∨ limit ≤ pc then 1 else 0
theorem onlyEntry : Gate.check words side setup = true := by decide +kernel

-- Every successful execution from entry ending anywhere in the
-- loop contains the actual setup. No assumption on input values,
-- number of iterations, or which earlier writes occurred.
theorem origin {e s w k t} (run : Edit.Runs words e 0 s w k t)
    (inside : header ≤ k ∧ k < limit) :
    t.v 31 = expected ∧ ∃ before atSetup start rest,
      w = before ++ rest ∧ Edit.Runs words e 0 s before setup atSetup ∧
      Edit.Runs words (Edit.replay e before) setup atSetup [] header start ∧
      start.v 31 = expected ∧
      Edit.Runs words (Edit.replay e before) header start rest k t := by
  have right := Nat.lt_of_lt_of_le layout.1 inside.1
  have drop : side k < side 0 := by
    simp [side,Nat.not_le.mpr right,Nat.not_le.mpr inside.2]
  obtain ⟨before,atSetup,rest,eq,prior,afterSetup⟩ := Gate.through onlyEntry run drop
  obtain ⟨start,init,mask,built⟩ := pattern (Edit.replay e before) atSetup
  have restRun := Gate.suffix afterSetup setupCode built (by rw [setupLength]; exact inside.1)
  rw [setupLength] at restRun
  have live : region k = 1 := by
    simp [region,Live.interval,Nat.not_lt.mpr inside.1,inside.2]
  have kept := (Live.through closed restRun).2 (by decide +kernel) live
  exact ⟨(kept.2.1 31 rfl).trans mask,before,atSetup,start,rest,eq,prior,
    Edit.pureRun init,mask,restRun⟩

#print axioms origin
end Line.Mask
