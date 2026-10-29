import SClean.Split.Safety.PoolPolicyFacts06

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_49 : poolPolicyChunk 49 = true := by decide +kernel
theorem pool_policy_chunk_50 : poolPolicyChunk 50 = true := by decide +kernel
theorem pool_policy_chunk_51 : poolPolicyChunk 51 = true := by decide +kernel
theorem pool_policy_chunk_52 : poolPolicyChunk 52 = true := by decide +kernel
theorem pool_policy_chunk_53 : poolPolicyChunk 53 = true := by decide +kernel
theorem pool_policy_chunk_54 : poolPolicyChunk 54 = true := by decide +kernel
theorem pool_policy_chunk_55 : poolPolicyChunk 55 = true := by decide +kernel

end SClean.Split.Safety
