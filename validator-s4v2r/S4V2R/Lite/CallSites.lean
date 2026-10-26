import S4V2R.Lite.Assembly
import S4Shape.Callee.LiteWirePrep

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — the recipe floor has only prepared-call residuals, with every internal and terminal-body field closed.
namespace S4V2R.Lite
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape Callee
open Lower.FragmentV1 Lower.FragmentV1Alloc Lower.FragmentV1.S4Homes

theorem lite_recipe_refines_of_root_refines (root : Callee.RootRefines program LaserFragment.fn_935) :
    Refines lexerS3 liteRecipeImage.toArtifact := by
  obtain ⟨complete,observations⟩ := substitution_and_composition (entry_transport Stage.validated) root
  have compatible := ((S4Homes.placementSound atomicWide).1 _ _ _ recipe_compiles).2.2.2.1
  have frozenCompatible : FragmentV1Machine.Compatible liteRecipeImage.toArtifact lexerS3 := by
    rw [← compatible_eq]
    exact compatible
  exact canonical_transport liteRecipeImage.toArtifact
    (S4V2R.recipe_lowering program Stage.allocation liteRecipeImage recipe_compiles
      program_contract complete (coverage_of_compatible _ frozenCompatible)) observations

/-- Three groups containing exactly five call-site obligations; no internal,
root-body, helper-refinement, relation, or compiler hypothesis remains. -/
theorem lite_recipe_refines_of_call_sites
    (vendor : LiteWire.VendorCallSites)
    (scan : LiteWire.ScanCallSites)
    (root : LiteWire.RootCallSites) :
    Refines lexerS3 liteRecipeImage.toArtifact :=
  lite_recipe_refines_of_root_refines (LiteWire.lex_spans_refines vendor scan root)

theorem lite_recipe_refines_of_terminal_call_sites
    (vendor : LiteWire.VendorCallSites) (scan : LiteWire.ScanCallSites)
    (root : LiteWire.TerminalRootCallSites) : Refines lexerS3 liteRecipeImage.toArtifact :=
  lexer_lite_recipe_refines_of_rows (LiteWire.scan_rows vendor scan)
    LiteWire.rootRelation (LiteWire.root_rows root)

/-- Expanded interface for direct substitution of the generic prep assembly's
outputs, without constructing a row bundle at the use site. -/
theorem lite_recipe_refines_of_explicit_call_sites
    (vendor : CallSites program vendorRow (Sync (fun _ _ _ => False) [])
      Bool (vendorCallees V2.shapeIdent) (fun _ => True))
    (number : CallSites program numberRow (Sync (fun _ _ _ => False) [])
      Unit LiteWire.numberCallees (fun _ => True))
    (template : CallSites program templateRow (Sync templateWrites [])
      Bool LiteWire.templateCallees (fun _ => True))
    (scan : CallSites program Callee.Lite.scanRow (Sync scanWritesFor scanMutable)
      Callee.Lite.ScanCall Callee.Lite.scanCallees (fun _ => True))
    (root : CallSites program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Callee.Lite.RootCall Callee.Lite.rootCallees (fun _ => True)) :
    Refines lexerS3 liteRecipeImage.toArtifact :=
  lite_recipe_refines_of_call_sites vendor ⟨number,template,scan⟩ root

theorem lite_recipe_refines_of_prep_rows
    (vendor : PreparedSiteRows program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []
      Bool (vendorCallees V2.shapeIdent) (fun _ => True))
    (scan : LiteWire.ScanPrepRows) (root : LiteWire.RootPrepRows) :
    Refines lexerS3 liteRecipeImage.toArtifact :=
  lite_recipe_refines_of_call_sites (vendor_call_sites_of_prep_rows vendor)
    (LiteWire.scan_sites_of_prep_rows scan) (LiteWire.root_sites_of_prep_rows root)

#print axioms lite_recipe_refines_of_call_sites
#print axioms lite_recipe_refines_of_explicit_call_sites
#print axioms lite_recipe_refines_of_prep_rows
end S4V2R.Lite
