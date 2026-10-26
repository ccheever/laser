import S4Shape.Image

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

theorem shape_compiles : compiler.compile shapeProgram = .ok shapeImage := by sorry

/-- Derive compile_with through the checked allocation witness, avoiding
reduction of either concrete whole-compilation API. -/
theorem shape_compiles_with : compiler.compile_with shapeProgram shapeAllocation = .ok shapeImage := by
  obtain ⟨candidate, compiled⟩ := placementSound.2 shapeProgram shapeImage shape_compiles
  have allocation := (placementSound.1 shapeProgram candidate shapeImage compiled).2.2.1
  have same : candidate = shapeAllocation := allocation.symm.trans image_allocation
  subst candidate
  exact compiled

end S4Shape
