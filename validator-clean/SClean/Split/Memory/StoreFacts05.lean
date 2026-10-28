import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_080 : storeChunk 80 = true := by decide +kernel
theorem store_chunk_081 : storeChunk 81 = true := by decide +kernel
theorem store_chunk_082 : storeChunk 82 = true := by decide +kernel
theorem store_chunk_083 : storeChunk 83 = true := by decide +kernel
theorem store_chunk_084 : storeChunk 84 = true := by decide +kernel
theorem store_chunk_085 : storeChunk 85 = true := by decide +kernel
theorem store_chunk_086 : storeChunk 86 = true := by decide +kernel
theorem store_chunk_087 : storeChunk 87 = true := by decide +kernel
theorem store_chunk_088 : storeChunk 88 = true := by decide +kernel
theorem store_chunk_089 : storeChunk 89 = true := by decide +kernel
theorem store_chunk_090 : storeChunk 90 = true := by decide +kernel
theorem store_chunk_091 : storeChunk 91 = true := by decide +kernel
theorem store_chunk_092 : storeChunk 92 = true := by decide +kernel
theorem store_chunk_093 : storeChunk 93 = true := by decide +kernel
theorem store_chunk_094 : storeChunk 94 = true := by decide +kernel
theorem store_chunk_095 : storeChunk 95 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_05 (offset : Nat) (bound : offset < 16) : storeChunk (80+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_080
  · subst offset
    exact store_chunk_081
  · subst offset
    exact store_chunk_082
  · subst offset
    exact store_chunk_083
  · subst offset
    exact store_chunk_084
  · subst offset
    exact store_chunk_085
  · subst offset
    exact store_chunk_086
  · subst offset
    exact store_chunk_087
  · subst offset
    exact store_chunk_088
  · subst offset
    exact store_chunk_089
  · subst offset
    exact store_chunk_090
  · subst offset
    exact store_chunk_091
  · subst offset
    exact store_chunk_092
  · subst offset
    exact store_chunk_093
  · subst offset
    exact store_chunk_094
  · subst offset
    exact store_chunk_095

end SClean.Split.Memory
