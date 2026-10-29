import SClean.Split.Safety.PoolPolicyFacts00

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_07 : poolPolicyChunk 7 = true := by decide +kernel
theorem pool_policy_chunk_08 : poolPolicyChunk 8 = true := by decide +kernel
theorem pool_policy_chunk_09 : poolPolicyChunk 9 = true := by decide +kernel
theorem pool_policy_chunk_10 : poolPolicyChunk 10 = true := by decide +kernel
theorem pool_policy_chunk_11 : poolPolicyChunk 11 = true := by decide +kernel
theorem pool_policy_chunk_12 : poolPolicyChunk 12 = true := by decide +kernel
theorem pool_policy_chunk_13 : poolPolicyChunk 13 = true := by decide +kernel

end SClean.Split.Safety
