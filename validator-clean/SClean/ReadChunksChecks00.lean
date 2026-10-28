import SClean.ReadShapeFacts00

namespace SClean.ReadChunksChecks00
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : ReadShape.blockCheck (0+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact ReadShapeFacts.chunk_000
  · subst offset
    exact ReadShapeFacts.chunk_001
  · subst offset
    exact ReadShapeFacts.chunk_002
  · subst offset
    exact ReadShapeFacts.chunk_003
  · subst offset
    exact ReadShapeFacts.chunk_004
  · subst offset
    exact ReadShapeFacts.chunk_005
  · subst offset
    exact ReadShapeFacts.chunk_006
  · subst offset
    exact ReadShapeFacts.chunk_007
  · subst offset
    exact ReadShapeFacts.chunk_008
  · subst offset
    exact ReadShapeFacts.chunk_009
  · subst offset
    exact ReadShapeFacts.chunk_010
  · subst offset
    exact ReadShapeFacts.chunk_011
  · subst offset
    exact ReadShapeFacts.chunk_012
  · subst offset
    exact ReadShapeFacts.chunk_013
  · subst offset
    exact ReadShapeFacts.chunk_014
  · subst offset
    exact ReadShapeFacts.chunk_015

end SClean.ReadChunksChecks00
