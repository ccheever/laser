import S4Shape.Image

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

theorem shape_coverage : FragmentV1Machine.Coverage shapeProgram shapeImage.toArtifact := by sorry

end S4Shape
