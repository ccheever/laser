import SClean.Split.Safety.PoolPolicyFacts01

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_14 : poolPolicyChunk 14 = true := by decide +kernel
theorem pool_policy_chunk_15 : poolPolicyChunk 15 = true := by decide +kernel
theorem pool_policy_chunk_16 : poolPolicyChunk 16 = true := by decide +kernel
theorem pool_policy_chunk_17 : poolPolicyChunk 17 = true := by decide +kernel
theorem pool_policy_chunk_18 : poolPolicyChunk 18 = true := by decide +kernel
theorem pool_policy_chunk_19 : poolPolicyChunk 19 = true := by decide +kernel
theorem pool_policy_chunk_20 : poolPolicyChunk 20 = true := by decide +kernel

end SClean.Split.Safety
