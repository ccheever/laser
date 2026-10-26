import S4V2R.Lite.CallSites
import S4Shape.V2.Prep.VendorClosed
import S4Shape.V2.Prep.ScanLiteClosed
import S4Shape.V2.Prep.RootLiteClosed

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — the V2-lite floor: canonical Refines of the frozen lexer by the recipe-compiled V2-lite image, with no hypotheses.
namespace S4V2R.Lite
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem lexer_lite_recipe_refines : Refines lexerS3 liteRecipeImage.toArtifact :=
  lite_recipe_refines_of_call_sites S4Shape.Callee.lite_vendor_call_sites
    S4Shape.Callee.ScanCoverage.literal_scan_sites S4Shape.Callee.lite_wire_root_call_sites_closed

#print axioms lexer_lite_recipe_refines
end S4V2R.Lite
