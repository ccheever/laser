import SClean.Split.Memory.StoreShape

namespace SClean.Split.Memory
-- @ref LLP 0002.003#34-producers — kernel-check every actual source and projected store pair.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem store_chunk_000 : storeChunk 0 = true := by decide +kernel
theorem store_chunk_001 : storeChunk 1 = true := by decide +kernel
theorem store_chunk_002 : storeChunk 2 = true := by decide +kernel
theorem store_chunk_003 : storeChunk 3 = true := by decide +kernel
theorem store_chunk_004 : storeChunk 4 = true := by decide +kernel
theorem store_chunk_005 : storeChunk 5 = true := by decide +kernel
theorem store_chunk_006 : storeChunk 6 = true := by decide +kernel
theorem store_chunk_007 : storeChunk 7 = true := by decide +kernel
theorem store_chunk_008 : storeChunk 8 = true := by decide +kernel
theorem store_chunk_009 : storeChunk 9 = true := by decide +kernel
theorem store_chunk_010 : storeChunk 10 = true := by decide +kernel
theorem store_chunk_011 : storeChunk 11 = true := by decide +kernel
theorem store_chunk_012 : storeChunk 12 = true := by decide +kernel
theorem store_chunk_013 : storeChunk 13 = true := by decide +kernel
theorem store_chunk_014 : storeChunk 14 = true := by decide +kernel
theorem store_chunk_015 : storeChunk 15 = true := by decide +kernel

set_option backward.isDefEq.respectTransparency true
theorem store_group_00 (offset : Nat) (bound : offset < 16) : storeChunk (0+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact store_chunk_000
  · subst offset
    exact store_chunk_001
  · subst offset
    exact store_chunk_002
  · subst offset
    exact store_chunk_003
  · subst offset
    exact store_chunk_004
  · subst offset
    exact store_chunk_005
  · subst offset
    exact store_chunk_006
  · subst offset
    exact store_chunk_007
  · subst offset
    exact store_chunk_008
  · subst offset
    exact store_chunk_009
  · subst offset
    exact store_chunk_010
  · subst offset
    exact store_chunk_011
  · subst offset
    exact store_chunk_012
  · subst offset
    exact store_chunk_013
  · subst offset
    exact store_chunk_014
  · subst offset
    exact store_chunk_015

end SClean.Split.Memory
