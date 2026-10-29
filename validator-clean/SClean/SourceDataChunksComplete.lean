import SClean.SourceDataChunksChecks00
import SClean.SourceDataChunksChecks01
import SClean.SourceDataChunksChecks02
import SClean.SourceDataChunksChecks03
import SClean.SourceDataChunksChecks04

namespace SClean.SourceDataChunksComplete
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (index : Nat) (bound : index < 135) : DataDemand.sourceCheck (index) = true := by
  have choices : index/32 = 0 ∨ index/32 = 1 ∨ index/32 = 2 ∨ index/32 = 3 ∨ index/32 = 4 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4
  · have same : index = 0+index%32 := by omega
    have result := SourceDataChunksChecks00.checked (index%32) (by omega)
    simpa only [←same] using result
  · have same : index = 32+index%32 := by omega
    have result := SourceDataChunksChecks01.checked (index%32) (by omega)
    simpa only [←same] using result
  · have same : index = 64+index%32 := by omega
    have result := SourceDataChunksChecks02.checked (index%32) (by omega)
    simpa only [←same] using result
  · have same : index = 96+index%32 := by omega
    have result := SourceDataChunksChecks03.checked (index%32) (by omega)
    simpa only [←same] using result
  · have same : index = 128+index%32 := by omega
    have result := SourceDataChunksChecks04.checked (index%32) (by omega)
    simpa only [←same] using result

#print axioms checked
end SClean.SourceDataChunksComplete
