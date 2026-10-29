import SClean.Split.Memory.StoreFacts00
import SClean.Split.Memory.StoreFacts01
import SClean.Split.Memory.StoreFacts02
import SClean.Split.Memory.StoreFacts03
import SClean.Split.Memory.StoreFacts04
import SClean.Split.Memory.StoreFacts05
import SClean.Split.Memory.StoreFacts06
import SClean.Split.Memory.StoreFacts07
import SClean.Split.Memory.StoreFacts08

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — expose the complete store schedule through bounded kernel certificates.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem store_chunk (index : Nat) (bound : index < 141) : storeChunk index = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8
  · have same : index = 0+index%16 := by omega
    have checked := store_group_00 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 16+index%16 := by omega
    have checked := store_group_01 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 32+index%16 := by omega
    have checked := store_group_02 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 48+index%16 := by omega
    have checked := store_group_03 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 64+index%16 := by omega
    have checked := store_group_04 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 80+index%16 := by omega
    have checked := store_group_05 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 96+index%16 := by omega
    have checked := store_group_06 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 112+index%16 := by omega
    have checked := store_group_07 (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 128+index%16 := by omega
    have checked := store_group_08 (index%16) (by omega)
    simpa only [←same] using checked

theorem store_schedule (index : Nat) (bound : index < 8985) :
    StoreForm (Position.source index) (projectedAt index) := by
  have checked := store_chunk (index/64) (by omega)
  unfold storeChunk at checked
  have within : index%64 < (Array.range (min 64 (8985-64*(index/64)))).size := by
    simp only [Array.size_range]; omega
  have row := Array.all_eq_true.mp checked (index%64) within
  rw [Array.getElem_range] at row
  have same : 64*(index/64)+index%64 = index := by omega
  apply storeShape_sound
  simpa only [same] using row

#print axioms store_schedule
end SClean.Split.Memory
