import SClean.Split.Safety.PoolPolicy

/-!
[inferred] Kernel-check the local pool-site policy in bounded batches.
-- @ref LLP 0002.003#34-producers — identify the guarded pool case in the exact finite table execution.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pool_policy_chunk_00 : poolPolicyChunk 0 = true := by decide +kernel
theorem pool_policy_chunk_01 : poolPolicyChunk 1 = true := by decide +kernel
theorem pool_policy_chunk_02 : poolPolicyChunk 2 = true := by decide +kernel
theorem pool_policy_chunk_03 : poolPolicyChunk 3 = true := by decide +kernel
theorem pool_policy_chunk_04 : poolPolicyChunk 4 = true := by decide +kernel
theorem pool_policy_chunk_05 : poolPolicyChunk 5 = true := by decide +kernel
theorem pool_policy_chunk_06 : poolPolicyChunk 6 = true := by decide +kernel

end SClean.Split.Safety
