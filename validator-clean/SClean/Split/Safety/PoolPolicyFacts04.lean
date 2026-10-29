import SClean.Split.Safety.PoolPolicyFacts03

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_28 : poolPolicyChunk 28 = true := by decide +kernel
theorem pool_policy_chunk_29 : poolPolicyChunk 29 = true := by decide +kernel
theorem pool_policy_chunk_30 : poolPolicyChunk 30 = true := by decide +kernel
theorem pool_policy_chunk_31 : poolPolicyChunk 31 = true := by decide +kernel
theorem pool_policy_chunk_32 : poolPolicyChunk 32 = true := by decide +kernel
theorem pool_policy_chunk_33 : poolPolicyChunk 33 = true := by decide +kernel
theorem pool_policy_chunk_34 : poolPolicyChunk 34 = true := by decide +kernel

end SClean.Split.Safety
