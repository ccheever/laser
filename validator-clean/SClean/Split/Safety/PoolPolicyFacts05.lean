import SClean.Split.Safety.PoolPolicyFacts04

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_35 : poolPolicyChunk 35 = true := by decide +kernel
theorem pool_policy_chunk_36 : poolPolicyChunk 36 = true := by decide +kernel
theorem pool_policy_chunk_37 : poolPolicyChunk 37 = true := by decide +kernel
theorem pool_policy_chunk_38 : poolPolicyChunk 38 = true := by decide +kernel
theorem pool_policy_chunk_39 : poolPolicyChunk 39 = true := by decide +kernel
theorem pool_policy_chunk_40 : poolPolicyChunk 40 = true := by decide +kernel
theorem pool_policy_chunk_41 : poolPolicyChunk 41 = true := by decide +kernel

end SClean.Split.Safety
