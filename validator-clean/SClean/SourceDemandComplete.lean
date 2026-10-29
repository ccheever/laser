import SClean.SourceDemandChecks00
import SClean.SourceDemandChecks01
import SClean.SourceDemandChecks02
import SClean.SourceDemandChecks03
import SClean.SourceDemandChecks04
import SClean.SourceDemandChecks05
import SClean.SourceDemandChecks06
import SClean.SourceDemandChecks07
import SClean.SourceDemandChecks08

namespace SClean.SourceDemandComplete
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (index : Nat) (bound : index < 135) : Demand.blockCheck (index) = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8
  · have same : index = 0+index%16 := by omega
    have result := SourceDemandChecks00.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 16+index%16 := by omega
    have result := SourceDemandChecks01.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 32+index%16 := by omega
    have result := SourceDemandChecks02.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 48+index%16 := by omega
    have result := SourceDemandChecks03.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 64+index%16 := by omega
    have result := SourceDemandChecks04.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 80+index%16 := by omega
    have result := SourceDemandChecks05.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 96+index%16 := by omega
    have result := SourceDemandChecks06.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 112+index%16 := by omega
    have result := SourceDemandChecks07.checked (index%16) (by omega)
    simpa only [←same] using result
  · have same : index = 128+index%16 := by omega
    have result := SourceDemandChecks08.checked (index%16) (by omega)
    simpa only [←same] using result

#print axioms checked
end SClean.SourceDemandComplete
