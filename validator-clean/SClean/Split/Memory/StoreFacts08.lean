import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_128 : storeChunk 128 = true := by decide +kernel
theorem store_chunk_129 : storeChunk 129 = true := by decide +kernel
theorem store_chunk_130 : storeChunk 130 = true := by decide +kernel
theorem store_chunk_131 : storeChunk 131 = true := by decide +kernel
theorem store_chunk_132 : storeChunk 132 = true := by decide +kernel
theorem store_chunk_133 : storeChunk 133 = true := by decide +kernel
theorem store_chunk_134 : storeChunk 134 = true := by decide +kernel
theorem store_chunk_135 : storeChunk 135 = true := by decide +kernel
theorem store_chunk_136 : storeChunk 136 = true := by decide +kernel
theorem store_chunk_137 : storeChunk 137 = true := by decide +kernel
theorem store_chunk_138 : storeChunk 138 = true := by decide +kernel
theorem store_chunk_139 : storeChunk 139 = true := by decide +kernel
theorem store_chunk_140 : storeChunk 140 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_08 (offset : Nat) (bound : offset < 13) : storeChunk (128+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12
  · subst offset
    exact store_chunk_128
  · subst offset
    exact store_chunk_129
  · subst offset
    exact store_chunk_130
  · subst offset
    exact store_chunk_131
  · subst offset
    exact store_chunk_132
  · subst offset
    exact store_chunk_133
  · subst offset
    exact store_chunk_134
  · subst offset
    exact store_chunk_135
  · subst offset
    exact store_chunk_136
  · subst offset
    exact store_chunk_137
  · subst offset
    exact store_chunk_138
  · subst offset
    exact store_chunk_139
  · subst offset
    exact store_chunk_140

end SClean.Split.Memory
