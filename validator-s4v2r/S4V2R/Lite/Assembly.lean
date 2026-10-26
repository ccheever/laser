import S4V2R.Lowering
import S4V2R.Lite.DeployedImage
import S4V2R.Lite.Entry
import S4Shape.Callee.Lite

-- @ref LLP 0002.003#118-s4-the-route — the callee-only floor uses exactly the remaining callee rows.
namespace S4V2R.Lite
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes S4Shape

set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem program_contract : ProgramContract program := by
  refine ⟨Stage.validated,Stage.entry_shape,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  all_goals first
    | simpa only [entry_eq] using lexerS3_programContract.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.2.2.1
    | simpa only [entry_eq] using lexerS3_programContract.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.2.2.1
    | simpa only [Program.layout,layouts_eq] using lexerS3_programContract.2.2.2.2.2.2.2.2.2.2

/-- No compilation, certificate, ingress, coverage or entry assumption remains. -/
theorem lexer_lite_recipe_refines_of_rows
    (scanRows : Callee.Lite.ScanRows)
    (R : Callee.RootRelated program LaserFragment.fn_935)
    (rootRows : Callee.Lite.RootRows R) :
    Refines lexerS3 liteRecipeImage.toArtifact := by
  have root := Callee.Lite.lex_spans_refines R rootRows (Callee.Lite.scan_refines scanRows)
  obtain ⟨complete,observations⟩ := substitution_and_composition (entry_transport Stage.validated) root
  have compatible := ((S4Homes.placementSound atomicWide).1 _ _ _ recipe_compiles).2.2.2.1
  have frozenCompatible : FragmentV1Machine.Compatible liteRecipeImage.toArtifact lexerS3 := by
    rw [← compatible_eq]
    exact compatible
  exact canonical_transport liteRecipeImage.toArtifact
    (S4V2R.recipe_lowering program Stage.allocation liteRecipeImage recipe_compiles
      program_contract complete (coverage_of_compatible _ frozenCompatible)) observations

#print axioms program_contract
#print axioms lexer_lite_recipe_refines_of_rows
end S4V2R.Lite
