import SClean.Split.Safety.PoolPolicyFacts02

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_21 : poolPolicyChunk 21 = true := by decide +kernel
theorem pool_policy_chunk_22 : poolPolicyChunk 22 = true := by decide +kernel
theorem pool_policy_chunk_23 : poolPolicyChunk 23 = true := by decide +kernel
theorem pool_policy_chunk_24 : poolPolicyChunk 24 = true := by decide +kernel
theorem pool_policy_chunk_25 : poolPolicyChunk 25 = true := by decide +kernel
theorem pool_policy_chunk_26 : poolPolicyChunk 26 = true := by decide +kernel
theorem pool_policy_chunk_27 : poolPolicyChunk 27 = true := by decide +kernel

end SClean.Split.Safety
