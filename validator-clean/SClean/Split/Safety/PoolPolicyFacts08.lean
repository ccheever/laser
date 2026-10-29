import SClean.Split.Safety.PoolPolicyFacts07

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_56 : poolPolicyChunk 56 = true := by decide +kernel

end SClean.Split.Safety
