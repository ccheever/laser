import SClean.Split.Safety.CallEdgeFacts07

/-!
[inferred] Kernel-checked call-context existence in the frozen demand rows.
-- @ref LLP 0002.003#34-producers — validate actual call graph coverage locally.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem call_edge_facts_08 : (Array.range 15).all (fun offset => callEdgeChunk (120+offset)) = true := by decide +kernel

end SClean.Split.Safety
