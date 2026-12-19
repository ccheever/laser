-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Ground
namespace Trail.Feed.Charge
open ArmBlock Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

-- Original writer leaves ID 4 in x7. The other writer clears x6.
-- Test each against the wrong caller and actual delivery request.
theorem crossed :
    firstVisit caller.ops (fun u b =>
      let wrong := if W (u.r 6) == 0 then 0 else 4
      !selected.test answer u && match b with
      | none => false
      | some t => W (t.regs.r 2) == wrong && W (t.regs.r 2) != W answer) = true := by
  decide +kernel

#print axioms crossed
end Trail.Feed.Charge
