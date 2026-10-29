import SClean.Split.Safety.PoolPolicyFacts05

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_42 : poolPolicyChunk 42 = true := by decide +kernel
theorem pool_policy_chunk_43 : poolPolicyChunk 43 = true := by decide +kernel
theorem pool_policy_chunk_44 : poolPolicyChunk 44 = true := by decide +kernel
theorem pool_policy_chunk_45 : poolPolicyChunk 45 = true := by decide +kernel
theorem pool_policy_chunk_46 : poolPolicyChunk 46 = true := by decide +kernel
theorem pool_policy_chunk_47 : poolPolicyChunk 47 = true := by decide +kernel
theorem pool_policy_chunk_48 : poolPolicyChunk 48 = true := by decide +kernel

end SClean.Split.Safety
