import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_064 : storeChunk 64 = true := by decide +kernel
theorem store_chunk_065 : storeChunk 65 = true := by decide +kernel
theorem store_chunk_066 : storeChunk 66 = true := by decide +kernel
theorem store_chunk_067 : storeChunk 67 = true := by decide +kernel
theorem store_chunk_068 : storeChunk 68 = true := by decide +kernel
theorem store_chunk_069 : storeChunk 69 = true := by decide +kernel
theorem store_chunk_070 : storeChunk 70 = true := by decide +kernel
theorem store_chunk_071 : storeChunk 71 = true := by decide +kernel
theorem store_chunk_072 : storeChunk 72 = true := by decide +kernel
theorem store_chunk_073 : storeChunk 73 = true := by decide +kernel
theorem store_chunk_074 : storeChunk 74 = true := by decide +kernel
theorem store_chunk_075 : storeChunk 75 = true := by decide +kernel
theorem store_chunk_076 : storeChunk 76 = true := by decide +kernel
theorem store_chunk_077 : storeChunk 77 = true := by decide +kernel
theorem store_chunk_078 : storeChunk 78 = true := by decide +kernel
theorem store_chunk_079 : storeChunk 79 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_04 (offset : Nat) (bound : offset < 16) : storeChunk (64+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_064
  · subst offset
    exact store_chunk_065
  · subst offset
    exact store_chunk_066
  · subst offset
    exact store_chunk_067
  · subst offset
    exact store_chunk_068
  · subst offset
    exact store_chunk_069
  · subst offset
    exact store_chunk_070
  · subst offset
    exact store_chunk_071
  · subst offset
    exact store_chunk_072
  · subst offset
    exact store_chunk_073
  · subst offset
    exact store_chunk_074
  · subst offset
    exact store_chunk_075
  · subst offset
    exact store_chunk_076
  · subst offset
    exact store_chunk_077
  · subst offset
    exact store_chunk_078
  · subst offset
    exact store_chunk_079

end SClean.Split.Memory
