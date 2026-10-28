import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_032 : storeChunk 32 = true := by decide +kernel
theorem store_chunk_033 : storeChunk 33 = true := by decide +kernel
theorem store_chunk_034 : storeChunk 34 = true := by decide +kernel
theorem store_chunk_035 : storeChunk 35 = true := by decide +kernel
theorem store_chunk_036 : storeChunk 36 = true := by decide +kernel
theorem store_chunk_037 : storeChunk 37 = true := by decide +kernel
theorem store_chunk_038 : storeChunk 38 = true := by decide +kernel
theorem store_chunk_039 : storeChunk 39 = true := by decide +kernel
theorem store_chunk_040 : storeChunk 40 = true := by decide +kernel
theorem store_chunk_041 : storeChunk 41 = true := by decide +kernel
theorem store_chunk_042 : storeChunk 42 = true := by decide +kernel
theorem store_chunk_043 : storeChunk 43 = true := by decide +kernel
theorem store_chunk_044 : storeChunk 44 = true := by decide +kernel
theorem store_chunk_045 : storeChunk 45 = true := by decide +kernel
theorem store_chunk_046 : storeChunk 46 = true := by decide +kernel
theorem store_chunk_047 : storeChunk 47 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_02 (offset : Nat) (bound : offset < 16) : storeChunk (32+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_032
  · subst offset
    exact store_chunk_033
  · subst offset
    exact store_chunk_034
  · subst offset
    exact store_chunk_035
  · subst offset
    exact store_chunk_036
  · subst offset
    exact store_chunk_037
  · subst offset
    exact store_chunk_038
  · subst offset
    exact store_chunk_039
  · subst offset
    exact store_chunk_040
  · subst offset
    exact store_chunk_041
  · subst offset
    exact store_chunk_042
  · subst offset
    exact store_chunk_043
  · subst offset
    exact store_chunk_044
  · subst offset
    exact store_chunk_045
  · subst offset
    exact store_chunk_046
  · subst offset
    exact store_chunk_047

end SClean.Split.Memory
