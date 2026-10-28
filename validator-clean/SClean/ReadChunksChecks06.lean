import SClean.ReadShapeFacts06

namespace SClean.ReadChunksChecks06
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : ReadShape.blockCheck (96+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact ReadShapeFacts.chunk_096
  · subst offset
    exact ReadShapeFacts.chunk_097
  · subst offset
    exact ReadShapeFacts.chunk_098
  · subst offset
    exact ReadShapeFacts.chunk_099
  · subst offset
    exact ReadShapeFacts.chunk_100
  · subst offset
    exact ReadShapeFacts.chunk_101
  · subst offset
    exact ReadShapeFacts.chunk_102
  · subst offset
    exact ReadShapeFacts.chunk_103
  · subst offset
    exact ReadShapeFacts.chunk_104
  · subst offset
    exact ReadShapeFacts.chunk_105
  · subst offset
    exact ReadShapeFacts.chunk_106
  · subst offset
    exact ReadShapeFacts.chunk_107
  · subst offset
    exact ReadShapeFacts.chunk_108
  · subst offset
    exact ReadShapeFacts.chunk_109
  · subst offset
    exact ReadShapeFacts.chunk_110
  · subst offset
    exact ReadShapeFacts.chunk_111

end SClean.ReadChunksChecks06
