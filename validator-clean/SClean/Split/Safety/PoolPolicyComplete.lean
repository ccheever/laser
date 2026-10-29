import SClean.Split.Safety.PoolPolicyFacts08
import SClean.Split.Safety.PoolPolicySound

/-!
[inferred] Closed coverage of all 901 frozen cleanup blocks for pool-site identification.
-- @ref LLP 0002.003#34-producers — expose checked pool-site policy at every actual finite-table prefix.
-/
namespace SClean.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem pool_policy_chunk_checked (chunk : Nat) (bound : chunk < 57) : poolPolicyChunk chunk = true := by
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 ∨ chunk = 10 ∨ chunk = 11 ∨ chunk = 12 ∨ chunk = 13 ∨ chunk = 14 ∨ chunk = 15 ∨ chunk = 16 ∨ chunk = 17 ∨ chunk = 18 ∨ chunk = 19 ∨ chunk = 20 ∨ chunk = 21 ∨ chunk = 22 ∨ chunk = 23 ∨ chunk = 24 ∨ chunk = 25 ∨ chunk = 26 ∨ chunk = 27 ∨ chunk = 28 ∨ chunk = 29 ∨ chunk = 30 ∨ chunk = 31 ∨ chunk = 32 ∨ chunk = 33 ∨ chunk = 34 ∨ chunk = 35 ∨ chunk = 36 ∨ chunk = 37 ∨ chunk = 38 ∨ chunk = 39 ∨ chunk = 40 ∨ chunk = 41 ∨ chunk = 42 ∨ chunk = 43 ∨ chunk = 44 ∨ chunk = 45 ∨ chunk = 46 ∨ chunk = 47 ∨ chunk = 48 ∨ chunk = 49 ∨ chunk = 50 ∨ chunk = 51 ∨ chunk = 52 ∨ chunk = 53 ∨ chunk = 54 ∨ chunk = 55 ∨ chunk = 56 := by omega
  rcases choices with c0 | c1 | c2 | c3 | c4 | c5 | c6 | c7 | c8 | c9 | c10 | c11 | c12 | c13 | c14 | c15 | c16 | c17 | c18 | c19 | c20 | c21 | c22 | c23 | c24 | c25 | c26 | c27 | c28 | c29 | c30 | c31 | c32 | c33 | c34 | c35 | c36 | c37 | c38 | c39 | c40 | c41 | c42 | c43 | c44 | c45 | c46 | c47 | c48 | c49 | c50 | c51 | c52 | c53 | c54 | c55 | c56
  · rw [c0]; exact pool_policy_chunk_00
  · rw [c1]; exact pool_policy_chunk_01
  · rw [c2]; exact pool_policy_chunk_02
  · rw [c3]; exact pool_policy_chunk_03
  · rw [c4]; exact pool_policy_chunk_04
  · rw [c5]; exact pool_policy_chunk_05
  · rw [c6]; exact pool_policy_chunk_06
  · rw [c7]; exact pool_policy_chunk_07
  · rw [c8]; exact pool_policy_chunk_08
  · rw [c9]; exact pool_policy_chunk_09
  · rw [c10]; exact pool_policy_chunk_10
  · rw [c11]; exact pool_policy_chunk_11
  · rw [c12]; exact pool_policy_chunk_12
  · rw [c13]; exact pool_policy_chunk_13
  · rw [c14]; exact pool_policy_chunk_14
  · rw [c15]; exact pool_policy_chunk_15
  · rw [c16]; exact pool_policy_chunk_16
  · rw [c17]; exact pool_policy_chunk_17
  · rw [c18]; exact pool_policy_chunk_18
  · rw [c19]; exact pool_policy_chunk_19
  · rw [c20]; exact pool_policy_chunk_20
  · rw [c21]; exact pool_policy_chunk_21
  · rw [c22]; exact pool_policy_chunk_22
  · rw [c23]; exact pool_policy_chunk_23
  · rw [c24]; exact pool_policy_chunk_24
  · rw [c25]; exact pool_policy_chunk_25
  · rw [c26]; exact pool_policy_chunk_26
  · rw [c27]; exact pool_policy_chunk_27
  · rw [c28]; exact pool_policy_chunk_28
  · rw [c29]; exact pool_policy_chunk_29
  · rw [c30]; exact pool_policy_chunk_30
  · rw [c31]; exact pool_policy_chunk_31
  · rw [c32]; exact pool_policy_chunk_32
  · rw [c33]; exact pool_policy_chunk_33
  · rw [c34]; exact pool_policy_chunk_34
  · rw [c35]; exact pool_policy_chunk_35
  · rw [c36]; exact pool_policy_chunk_36
  · rw [c37]; exact pool_policy_chunk_37
  · rw [c38]; exact pool_policy_chunk_38
  · rw [c39]; exact pool_policy_chunk_39
  · rw [c40]; exact pool_policy_chunk_40
  · rw [c41]; exact pool_policy_chunk_41
  · rw [c42]; exact pool_policy_chunk_42
  · rw [c43]; exact pool_policy_chunk_43
  · rw [c44]; exact pool_policy_chunk_44
  · rw [c45]; exact pool_policy_chunk_45
  · rw [c46]; exact pool_policy_chunk_46
  · rw [c47]; exact pool_policy_chunk_47
  · rw [c48]; exact pool_policy_chunk_48
  · rw [c49]; exact pool_policy_chunk_49
  · rw [c50]; exact pool_policy_chunk_50
  · rw [c51]; exact pool_policy_chunk_51
  · rw [c52]; exact pool_policy_chunk_52
  · rw [c53]; exact pool_policy_chunk_53
  · rw [c54]; exact pool_policy_chunk_54
  · rw [c55]; exact pool_policy_chunk_55
  · rw [c56]; exact pool_policy_chunk_56

theorem pool_policy_checked (index : Nat) (bound : index < 901) : poolPolicyCheck index = true := by
  have checked := pool_policy_chunk_checked (index/16) (by omega)
  unfold poolPolicyChunk at checked
  have row := Array.all_eq_true.mp checked (index%16) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range,show 16*(index/16)+index%16 = index by omega] at row
  exact row

theorem cleanup_pool_policy_checked (context : CleanupBlock) (offset : Nat)
    (bound : offset < context.block.source.size) (before : Tables.State)
    (reached : tablePrefix context.block offset = some before) :
    poolPolicy (context.block.start+offset) context.block.source[offset] (Tables.interpret before) = true :=
  cleanup_pool_policy context (pool_policy_checked context.number context.bound) offset bound before reached

end SClean.Split.Safety
