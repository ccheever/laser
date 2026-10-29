import SClean.ReadShapeFacts01

namespace SClean.ReadChunksChecks01
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : ReadShape.blockCheck (16+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact ReadShapeFacts.chunk_016
  · subst offset
    exact ReadShapeFacts.chunk_017
  · subst offset
    exact ReadShapeFacts.chunk_018
  · subst offset
    exact ReadShapeFacts.chunk_019
  · subst offset
    exact ReadShapeFacts.chunk_020
  · subst offset
    exact ReadShapeFacts.chunk_021
  · subst offset
    exact ReadShapeFacts.chunk_022
  · subst offset
    exact ReadShapeFacts.chunk_023
  · subst offset
    exact ReadShapeFacts.chunk_024
  · subst offset
    exact ReadShapeFacts.chunk_025
  · subst offset
    exact ReadShapeFacts.chunk_026
  · subst offset
    exact ReadShapeFacts.chunk_027
  · subst offset
    exact ReadShapeFacts.chunk_028
  · subst offset
    exact ReadShapeFacts.chunk_029
  · subst offset
    exact ReadShapeFacts.chunk_030
  · subst offset
    exact ReadShapeFacts.chunk_031

end SClean.ReadChunksChecks01
