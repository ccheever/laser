import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_048 : storeChunk 48 = true := by decide +kernel
theorem store_chunk_049 : storeChunk 49 = true := by decide +kernel
theorem store_chunk_050 : storeChunk 50 = true := by decide +kernel
theorem store_chunk_051 : storeChunk 51 = true := by decide +kernel
theorem store_chunk_052 : storeChunk 52 = true := by decide +kernel
theorem store_chunk_053 : storeChunk 53 = true := by decide +kernel
theorem store_chunk_054 : storeChunk 54 = true := by decide +kernel
theorem store_chunk_055 : storeChunk 55 = true := by decide +kernel
theorem store_chunk_056 : storeChunk 56 = true := by decide +kernel
theorem store_chunk_057 : storeChunk 57 = true := by decide +kernel
theorem store_chunk_058 : storeChunk 58 = true := by decide +kernel
theorem store_chunk_059 : storeChunk 59 = true := by decide +kernel
theorem store_chunk_060 : storeChunk 60 = true := by decide +kernel
theorem store_chunk_061 : storeChunk 61 = true := by decide +kernel
theorem store_chunk_062 : storeChunk 62 = true := by decide +kernel
theorem store_chunk_063 : storeChunk 63 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_03 (offset : Nat) (bound : offset < 16) : storeChunk (48+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_048
  · subst offset
    exact store_chunk_049
  · subst offset
    exact store_chunk_050
  · subst offset
    exact store_chunk_051
  · subst offset
    exact store_chunk_052
  · subst offset
    exact store_chunk_053
  · subst offset
    exact store_chunk_054
  · subst offset
    exact store_chunk_055
  · subst offset
    exact store_chunk_056
  · subst offset
    exact store_chunk_057
  · subst offset
    exact store_chunk_058
  · subst offset
    exact store_chunk_059
  · subst offset
    exact store_chunk_060
  · subst offset
    exact store_chunk_061
  · subst offset
    exact store_chunk_062
  · subst offset
    exact store_chunk_063

end SClean.Split.Memory
