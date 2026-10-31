import SDscan.Split.Bridge.QuoteSlicesAssembly
import SDscan.Split.Bridge.Audit

/-! [observed] The unchanged headline, conditional on the internal slices.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep every open proof obligation explicit.
-/
namespace SDscan.Split.Bridge
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem headline_of_slices (replay : ReplayPrinciple) (p : PSlice) (o : OSlice)
    (helper : IHelperSlice) (inlineStep : IInlineSlice) (e : ESlice)
    (x1 : X1Slice) (x2 : X2Slice) : Refines lexerS3 dscanImage.toArtifact := by
  exact headline_of_bridge (stage_bridge_of_components
    (identifierBridge_of_slices replay p o helper inlineStep e) (quoteExtension_of_slices x1 x2))

#check PSlice
#check OSlice
#check IHelperSlice
#check IInlineSlice
#check ESlice
#check X1Slice
#check X2Slice
#print axioms headline_of_slices
end SDscan.Split.Bridge
