import SClean.Split.Safety.TwinFacts00

/-!
[inferred] Bounded kernel check for source relocation masks, chunks 16 through 31.
-- @ref LLP 0002.003#34-producers — check every source row without trusting evaluation outside the kernel.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem twin_facts_01 : (Array.range 16).all (fun offset => twinFormChunk (16+offset)) = true := by decide +kernel

end SClean.Split.Safety
