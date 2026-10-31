import SDscan.Headline
import SDscan.ImageCheck
import SDscan.ScanSpec
import SDscan.DecodeCheck
import SDscan.Split.ExampleRun
import SDscan.Split.Bridge.Headline

/-! [observed] Audit the closed headline, the four-row assembly, the literal, and non-vacuity.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no semantic row is postulated as an axiom.
-/
namespace SDscan.Audit

#check Split.HelperIdentRow
#check Split.InlineIdentRow
#check Split.QuoteRow
#check Split.LineRow
#check Split.lexer_dscan_refines_of_rows
#print axioms Split.lexer_dscan_refines_of_rows
#check (Split.Bridge.lexer_dscan_refines : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 dscanImage.toArtifact)
#print axioms Split.Bridge.lexer_dscan_refines
#print axioms ImageCheck.words_pin
#print axioms Split.ExampleRun.all_domains_inhabited
#print axioms Split.ExampleRun.target_completion

end SDscan.Audit
