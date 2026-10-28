import SClean.ReadShapeFacts05

namespace SClean.ReadChunksChecks05
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : ReadShape.blockCheck (80+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact ReadShapeFacts.chunk_080
  · subst offset
    exact ReadShapeFacts.chunk_081
  · subst offset
    exact ReadShapeFacts.chunk_082
  · subst offset
    exact ReadShapeFacts.chunk_083
  · subst offset
    exact ReadShapeFacts.chunk_084
  · subst offset
    exact ReadShapeFacts.chunk_085
  · subst offset
    exact ReadShapeFacts.chunk_086
  · subst offset
    exact ReadShapeFacts.chunk_087
  · subst offset
    exact ReadShapeFacts.chunk_088
  · subst offset
    exact ReadShapeFacts.chunk_089
  · subst offset
    exact ReadShapeFacts.chunk_090
  · subst offset
    exact ReadShapeFacts.chunk_091
  · subst offset
    exact ReadShapeFacts.chunk_092
  · subst offset
    exact ReadShapeFacts.chunk_093
  · subst offset
    exact ReadShapeFacts.chunk_094
  · subst offset
    exact ReadShapeFacts.chunk_095

end SClean.ReadChunksChecks05
