import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_112 : storeChunk 112 = true := by decide +kernel
theorem store_chunk_113 : storeChunk 113 = true := by decide +kernel
theorem store_chunk_114 : storeChunk 114 = true := by decide +kernel
theorem store_chunk_115 : storeChunk 115 = true := by decide +kernel
theorem store_chunk_116 : storeChunk 116 = true := by decide +kernel
theorem store_chunk_117 : storeChunk 117 = true := by decide +kernel
theorem store_chunk_118 : storeChunk 118 = true := by decide +kernel
theorem store_chunk_119 : storeChunk 119 = true := by decide +kernel
theorem store_chunk_120 : storeChunk 120 = true := by decide +kernel
theorem store_chunk_121 : storeChunk 121 = true := by decide +kernel
theorem store_chunk_122 : storeChunk 122 = true := by decide +kernel
theorem store_chunk_123 : storeChunk 123 = true := by decide +kernel
theorem store_chunk_124 : storeChunk 124 = true := by decide +kernel
theorem store_chunk_125 : storeChunk 125 = true := by decide +kernel
theorem store_chunk_126 : storeChunk 126 = true := by decide +kernel
theorem store_chunk_127 : storeChunk 127 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_07 (offset : Nat) (bound : offset < 16) : storeChunk (112+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_112
  · subst offset
    exact store_chunk_113
  · subst offset
    exact store_chunk_114
  · subst offset
    exact store_chunk_115
  · subst offset
    exact store_chunk_116
  · subst offset
    exact store_chunk_117
  · subst offset
    exact store_chunk_118
  · subst offset
    exact store_chunk_119
  · subst offset
    exact store_chunk_120
  · subst offset
    exact store_chunk_121
  · subst offset
    exact store_chunk_122
  · subst offset
    exact store_chunk_123
  · subst offset
    exact store_chunk_124
  · subst offset
    exact store_chunk_125
  · subst offset
    exact store_chunk_126
  · subst offset
    exact store_chunk_127

end SClean.Split.Memory
