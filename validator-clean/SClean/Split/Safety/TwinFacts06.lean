import SClean.Split.Safety.TwinFacts05

/-!
[inferred] Bounded kernel check for source relocation masks, chunks 96 through 111.
-- @ref LLP 0002.003#34-producers — check every source row without trusting evaluation outside the kernel.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem twin_facts_06 : (Array.range 16).all (fun offset => twinFormChunk (96+offset)) = true := by decide +kernel

end SClean.Split.Safety
