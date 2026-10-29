import SClean.Split.Safety.TwinFacts08

/-!
[inferred] Total logical access to the bounded source-relocation checks.
-- @ref LLP 0002.003#34-producers — expose only kernel-checked source mask facts.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] Position.source

theorem twin_chunk_checked (chunk : Nat) (bound : chunk < 141) : twinFormChunk chunk = true := by
  have choices : chunk/16 = 0 ∨ chunk/16 = 1 ∨ chunk/16 = 2 ∨ chunk/16 = 3 ∨ chunk/16 = 4 ∨ chunk/16 = 5 ∨ chunk/16 = 6 ∨ chunk/16 = 7 ∨ chunk/16 = 8 := by omega
  rcases choices with p0 | p1 | p2 | p3 | p4 | p5 | p6 | p7 | p8
  · have checked := Array.all_eq_true.mp twin_facts_00 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 0+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_01 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 16+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_02 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 32+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_03 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 48+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_04 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 64+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_05 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 80+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_06 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 96+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_07 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 112+chunk%16 = chunk by omega] using checked
  · have checked := Array.all_eq_true.mp twin_facts_08 (chunk%16) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range] at checked
    simpa only [show 128+chunk%16 = chunk by omega] using checked

theorem twin_row_checked (index : Nat) (bound : index < 8985) :
    twinForm index = true ∧ twinCarry index = true := by
  have checked := twin_chunk_checked (index/64) (by omega)
  have offsetBound : index%64 < min 64 (8985-64*(index/64)) := by omega
  have row := Array.all_eq_true.mp checked (index%64) (by simpa using offsetBound)
  rw [Array.getElem_range] at row
  simpa only [show 64*(index/64)+index%64 = index by omega,Bool.and_eq_true] using row

end SClean.Split.Safety
