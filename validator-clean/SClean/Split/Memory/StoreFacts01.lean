import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_016 : storeChunk 16 = true := by decide +kernel
theorem store_chunk_017 : storeChunk 17 = true := by decide +kernel
theorem store_chunk_018 : storeChunk 18 = true := by decide +kernel
theorem store_chunk_019 : storeChunk 19 = true := by decide +kernel
theorem store_chunk_020 : storeChunk 20 = true := by decide +kernel
theorem store_chunk_021 : storeChunk 21 = true := by decide +kernel
theorem store_chunk_022 : storeChunk 22 = true := by decide +kernel
theorem store_chunk_023 : storeChunk 23 = true := by decide +kernel
theorem store_chunk_024 : storeChunk 24 = true := by decide +kernel
theorem store_chunk_025 : storeChunk 25 = true := by decide +kernel
theorem store_chunk_026 : storeChunk 26 = true := by decide +kernel
theorem store_chunk_027 : storeChunk 27 = true := by decide +kernel
theorem store_chunk_028 : storeChunk 28 = true := by decide +kernel
theorem store_chunk_029 : storeChunk 29 = true := by decide +kernel
theorem store_chunk_030 : storeChunk 30 = true := by decide +kernel
theorem store_chunk_031 : storeChunk 31 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_01 (offset : Nat) (bound : offset < 16) : storeChunk (16+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_016
  · subst offset
    exact store_chunk_017
  · subst offset
    exact store_chunk_018
  · subst offset
    exact store_chunk_019
  · subst offset
    exact store_chunk_020
  · subst offset
    exact store_chunk_021
  · subst offset
    exact store_chunk_022
  · subst offset
    exact store_chunk_023
  · subst offset
    exact store_chunk_024
  · subst offset
    exact store_chunk_025
  · subst offset
    exact store_chunk_026
  · subst offset
    exact store_chunk_027
  · subst offset
    exact store_chunk_028
  · subst offset
    exact store_chunk_029
  · subst offset
    exact store_chunk_030
  · subst offset
    exact store_chunk_031

end SClean.Split.Memory
