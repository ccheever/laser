import SInline.Compilation
import SInline.Boundary
import SInline.Contract
import S4V2R.Lowering

/-!
[inferred] The compiler and canonical-entry portion of M3 is closed. The two
semantic inputs below remain explicit; this is not the requested headline.
-- @ref LLP 0002.003#34-producers — retain the existing generic recipe compiler and canonical refinement relation.
-/
namespace SInline
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes

theorem recipe_refines_of_source_transport (complete : S4Shape.SourceComplete inlineProgram)
    (observations : SameEntryObservation) : Refines lexerS3 inlineRecipeImage.toArtifact := by
  have programContract : ProgramContract inlineProgram := by
    exact program_contract_of_checks Stage.validated Stage.entry_shape
  have compatible := ((S4Homes.placementSound atomicWide).1 _ _ _ recipe_compiles).2.2.2.1
  have frozenCompatible : FragmentV1Machine.Compatible inlineRecipeImage.toArtifact lexerS3 := by
    rw [←compatible_eq]
    exact compatible
  exact canonical_transport inlineRecipeImage.toArtifact
    (S4V2R.recipe_lowering inlineProgram inlineAllocation inlineRecipeImage recipe_compiles programContract
      complete (coverage_of_compatible _ frozenCompatible)) observations

#print axioms recipe_refines_of_source_transport
end SInline
