import SClean.TargetDataChunksChecks00
import SClean.TargetDataChunksChecks01

namespace SClean.TargetDataChunksComplete
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (index : Nat) (bound : index < 57) : DataDemand.targetCheck (index) = true := by
  have choices : index/32 = 0 ∨ index/32 = 1 := by omega
  rcases choices with h0 | h1
  · have same : index = 0+index%32 := by omega
    have result := TargetDataChunksChecks00.checked (index%32) (by omega)
    simpa only [←same] using result
  · have same : index = 32+index%32 := by omega
    have result := TargetDataChunksChecks01.checked (index%32) (by omega)
    simpa only [←same] using result

#print axioms checked
end SClean.TargetDataChunksComplete
