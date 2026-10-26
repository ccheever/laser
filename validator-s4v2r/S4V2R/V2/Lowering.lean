import S4V2R.Lowering
import S4Shape.V2.CheckedCompilation
import S4Shape.V2.Contract
import S4Shape.V2.Boundary

-- @ref LLP 0002.003#118-s4-the-route — compose source substitution with generic recipe lowering.
namespace S4V2R.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes S4Shape

/-- Recipe analogue of V2's lowering/composition step, independent of any
particular recipe image. Compilation supplies every machine-level row. -/
theorem lexer_recipe_refines (candidate : AllocationCandidate) (image : Image)
    (compiled : (S4Homes.compiler atomicWide).compile_with S4Shape.V2.shapeProgram candidate = .ok image)
    (complete : SourceComplete S4Shape.V2.shapeProgram)
    (observations : S4Shape.V2.SameEntryObservation) : Refines lexerS3 image.toArtifact := by
  have compatible := ((S4Homes.placementSound atomicWide).1 _ _ _ compiled).2.2.2.1
  have frozenCompatible : FragmentV1Machine.Compatible image.toArtifact lexerS3 := by
    rw [← S4Shape.V2.compatible_eq]
    exact compatible
  exact S4Shape.V2.canonical_transport image.toArtifact
    (S4V2R.recipe_lowering S4Shape.V2.shapeProgram candidate image compiled
      (S4Shape.V2.program_contract_of_checks S4Shape.V2.shape_validated S4Shape.V2.entry_shape)
      complete (S4Shape.V2.coverage_of_compatible _ frozenCompatible)) observations

#print axioms lexer_recipe_refines
end S4V2R.V2
