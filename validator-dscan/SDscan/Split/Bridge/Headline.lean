import SDscan.Split.Bridge.Replay
import SDscan.Split.Bridge.SliceP
import SDscan.Split.Bridge.SliceO
import SDscan.Split.Bridge.SliceIH
import SDscan.Split.Bridge.SliceII
import SDscan.Split.Bridge.SliceE
import SDscan.Split.Bridge.SliceX1
import SDscan.Split.Bridge.SliceX2
import SDscan.Split.Bridge.SlicesAudit

/-! [observed] Integration: the shared stage bridge, the three open rows and the
unchanged frozen headline, all unconditional. Every hypothesis of
`headline_of_slices` is supplied by a proved slice; HelperIdent was proved
earlier. Nothing here is assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the canonical headline through the frozen four-row assembly.
-/
namespace SDscan.Split.Bridge
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false

theorem identifier_bridge : IdentifierBridge :=
  identifierBridge_of_slices replay_principle p_slice o_slice ihelper_slice i_inline_slice e_slice

theorem quote_extension : QuoteExtension := quoteExtension_of_slices x1_slice x2_slice

theorem stage_bridge : StageBridge := stage_bridge_of_components identifier_bridge quote_extension

theorem inline_ident_row : InlineIdentRow := inline_of_bridge stage_bridge
theorem quote_row : QuoteRow := quote_of_bridge stage_bridge
theorem line_row : LineRow := line_of_bridge stage_bridge

/-- [observed] The NEON direct-scan image refines the S3 lexer, through the
frozen four-row assembly with all four rows proved. -/
theorem lexer_dscan_refines : Refines lexerS3 dscanImage.toArtifact :=
  lexer_dscan_refines_of_rows HelperIdent.proof inline_ident_row quote_row line_row

#print axioms stage_bridge
#print axioms inline_ident_row
#print axioms quote_row
#print axioms line_row
#print axioms lexer_dscan_refines
end SDscan.Split.Bridge
