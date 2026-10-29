import SClean.Split.Safety.TwinFacts07

/-!
[inferred] Bounded kernel check for source relocation masks, chunks 128 through 140.
-- @ref LLP 0002.003#34-producers — check every source row without trusting evaluation outside the kernel.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem twin_facts_08 : (Array.range 13).all (fun offset => twinFormChunk (128+offset)) = true := by decide +kernel

end SClean.Split.Safety
