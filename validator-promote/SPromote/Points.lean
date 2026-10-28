import SPromote.Target

-- @ref LLP 0002.003#118-s4-the-route — bound every relocated point and its spill extent in the exact image.
namespace SPromote.Points
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem call_bounds : (List.range 8967).all (fun index =>
    decide (Target.point index+(Target.callAt index).length < 8985) &&
    decide (Target.point (index+1) = Target.point index+1+2*(Target.callAt index).length)) = true := by
  decide +kernel

theorem point_bounds (index : Nat) (bound : index < 8967) :
    Target.point index+(Target.callAt index).length < 8985 ∧
      Target.point (index+1) = Target.point index+1+2*(Target.callAt index).length := by
  have checked := List.all_eq_true.mp call_bounds index (List.mem_range.mpr bound)
  simpa only [Bool.and_eq_true,decide_eq_true_eq] using checked


#print axioms point_bounds
end SPromote.Points
