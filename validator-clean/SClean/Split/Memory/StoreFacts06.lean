import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_096 : storeChunk 96 = true := by decide +kernel
theorem store_chunk_097 : storeChunk 97 = true := by decide +kernel
theorem store_chunk_098 : storeChunk 98 = true := by decide +kernel
theorem store_chunk_099 : storeChunk 99 = true := by decide +kernel
theorem store_chunk_100 : storeChunk 100 = true := by decide +kernel
theorem store_chunk_101 : storeChunk 101 = true := by decide +kernel
theorem store_chunk_102 : storeChunk 102 = true := by decide +kernel
theorem store_chunk_103 : storeChunk 103 = true := by decide +kernel
theorem store_chunk_104 : storeChunk 104 = true := by decide +kernel
theorem store_chunk_105 : storeChunk 105 = true := by decide +kernel
theorem store_chunk_106 : storeChunk 106 = true := by decide +kernel
theorem store_chunk_107 : storeChunk 107 = true := by decide +kernel
theorem store_chunk_108 : storeChunk 108 = true := by decide +kernel
theorem store_chunk_109 : storeChunk 109 = true := by decide +kernel
theorem store_chunk_110 : storeChunk 110 = true := by decide +kernel
theorem store_chunk_111 : storeChunk 111 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_06 (offset : Nat) (bound : offset < 16) : storeChunk (96+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_096
  · subst offset
    exact store_chunk_097
  · subst offset
    exact store_chunk_098
  · subst offset
    exact store_chunk_099
  · subst offset
    exact store_chunk_100
  · subst offset
    exact store_chunk_101
  · subst offset
    exact store_chunk_102
  · subst offset
    exact store_chunk_103
  · subst offset
    exact store_chunk_104
  · subst offset
    exact store_chunk_105
  · subst offset
    exact store_chunk_106
  · subst offset
    exact store_chunk_107
  · subst offset
    exact store_chunk_108
  · subst offset
    exact store_chunk_109
  · subst offset
    exact store_chunk_110
  · subst offset
    exact store_chunk_111

end SClean.Split.Memory
