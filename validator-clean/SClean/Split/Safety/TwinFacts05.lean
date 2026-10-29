import SClean.Split.Safety.TwinFacts04

/-!
[inferred] Bounded kernel check for source relocation masks, chunks 80 through 95.
-- @ref LLP 0002.003#34-producers — check every source row without trusting evaluation outside the kernel.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem twin_facts_05 : (Array.range 16).all (fun offset => twinFormChunk (80+offset)) = true := by decide +kernel

end SClean.Split.Safety
