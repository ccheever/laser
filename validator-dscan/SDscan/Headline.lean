import SDscan.Split.Assembly

/-! [inferred] Eventual declaration, deliberately not asserted at phases 1–2:
`SDscan.lexer_dscan_refines : Refines lexerS3 dscanImage.toArtifact`.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish a frozen statement from a closed proof.
-/
namespace SDscan
open Validator Showcase.FragmentV1

def Headline : Prop := Refines lexerS3 dscanImage.toArtifact

theorem headline_of_rows (helper : Split.HelperIdentRow) (inlineIdent : Split.InlineIdentRow)
    (quote : Split.QuoteRow) (line : Split.LineRow) : Headline :=
  Split.lexer_dscan_refines_of_rows helper inlineIdent quote line

example : Split.HelperIdentRow → Split.InlineIdentRow → Split.QuoteRow → Split.LineRow →
    Refines lexerS3 dscanImage.toArtifact := Split.lexer_dscan_refines_of_rows

end SDscan
