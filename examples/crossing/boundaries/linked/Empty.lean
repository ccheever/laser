
namespace Laser.Machine.Caller.Ibex

-- Give the result of the common fold its application meaning. The
-- independent count theorem is unchanged by register allocation.
theorem checked_empty (rs : List Row) (small : 4 * rs.length < 2^32) :
    Fold.Image.Checked Fold.image ∧
    (Fold.sum (rows rs)).toNat = (rs.filter empty).length := by
  refine ⟨Fold.checked, ?_⟩
  have sz : (rows rs).length < 2^32 := by rw [size_rows]; exact small
  have aligned : (rows rs).length % 4 = 0 := by rw [size_rows]; omega
  have h := scheduled_tally rs small (rs.length+1) (by omega)
  rw [Fold.folded _ sz aligned _ (by rw [size_rows]; omega)] at h
  exact Option.some.inj h

#print axioms checked_empty

end Laser.Machine.Caller.Ibex
