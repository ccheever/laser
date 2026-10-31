import SDscan.Split.Bridge.InlineAssembly
import SDscan.Split.Bridge.QuoteAssembly
import SDscan.Split.Bridge.LineAssembly
import SDscan.Split.Assembly

/-! [inferred] The unchanged headline follows conditionally from the shared
bridge. This module does not assert that its hypothesis has been proved.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check the new boundary against the existing four-row assembly.
-/
namespace SDscan.Split.Bridge
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

theorem stage_bridge_of_components (identifiers : IdentifierBridge)
    (extendQuote : QuoteExtension) : StageBridge := by
  intro stage which slots good
  rcases which with equal | equal
  · subst stage
    exact identifiers slots good
  · subst stage
    exact extendQuote identifiers slots good

theorem headline_of_bridge (bridge : StageBridge) : Refines lexerS3 dscanImage.toArtifact :=
  lexer_dscan_refines_of_rows HelperIdent.proof (inline_of_bridge bridge)
    (quote_of_bridge bridge) (line_of_bridge bridge)

#check ReplayPrinciple
#check StageBridge
#print axioms inline_observation
#print axioms inline_of_bridge
#print axioms quote_of_bridge
#print axioms line_of_bridge
#print axioms stage_bridge_of_components
#print axioms headline_of_bridge
end SDscan.Split.Bridge
