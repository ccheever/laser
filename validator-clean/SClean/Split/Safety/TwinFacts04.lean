import SClean.Split.Safety.TwinFacts03

/-!
[inferred] Bounded kernel check for source relocation masks, chunks 64 through 79.
-- @ref LLP 0002.003#34-producers — check every source row without trusting evaluation outside the kernel.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem twin_facts_04 : (Array.range 16).all (fun offset => twinFormChunk (64+offset)) = true := by decide +kernel

end SClean.Split.Safety
