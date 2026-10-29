import SClean.LinkChunksChecks00
import SClean.LinkChunksChecks01
import SClean.LinkChunksChecks02
import SClean.LinkChunksChecks03
import SClean.LinkChunksChecks04
import SClean.LinkChunksChecks05
import SClean.LinkChunksChecks06
import SClean.LinkChunksChecks07
import SClean.LinkChunksChecks08

namespace SClean.LinkChunksComplete
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (index : Nat) (bound : index < 135) : Links.blockCheck (index) = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8
  · have same : index = 0+index%16 := by omega
    have result := LinkChunksChecks00.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 16+index%16 := by omega
    have result := LinkChunksChecks01.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 32+index%16 := by omega
    have result := LinkChunksChecks02.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 48+index%16 := by omega
    have result := LinkChunksChecks03.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 64+index%16 := by omega
    have result := LinkChunksChecks04.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 80+index%16 := by omega
    have result := LinkChunksChecks05.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 96+index%16 := by omega
    have result := LinkChunksChecks06.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 112+index%16 := by omega
    have result := LinkChunksChecks07.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 128+index%16 := by omega
    have result := LinkChunksChecks08.checked (index%16) (by omega)
    simpa only [←same] using result

#print axioms checked
end SClean.LinkChunksComplete
