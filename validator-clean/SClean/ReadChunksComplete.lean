import SClean.ReadChunksChecks00
import SClean.ReadChunksChecks01
import SClean.ReadChunksChecks02
import SClean.ReadChunksChecks03
import SClean.ReadChunksChecks04
import SClean.ReadChunksChecks05
import SClean.ReadChunksChecks06
import SClean.ReadChunksChecks07
import SClean.ReadChunksChecks08

namespace SClean.ReadChunksComplete
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (index : Nat) (bound : index < 141) : ReadShape.blockCheck (index) = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8
  · have same : index = 0+index%16 := by omega
    have result := ReadChunksChecks00.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 16+index%16 := by omega
    have result := ReadChunksChecks01.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 32+index%16 := by omega
    have result := ReadChunksChecks02.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 48+index%16 := by omega
    have result := ReadChunksChecks03.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 64+index%16 := by omega
    have result := ReadChunksChecks04.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 80+index%16 := by omega
    have result := ReadChunksChecks05.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 96+index%16 := by omega
    have result := ReadChunksChecks06.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 112+index%16 := by omega
    have result := ReadChunksChecks07.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 128+index%16 := by omega
    have result := ReadChunksChecks08.checked (index%16) (by omega)
    simpa only [←same] using result

#print axioms checked
end SClean.ReadChunksComplete
