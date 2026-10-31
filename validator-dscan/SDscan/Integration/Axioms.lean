import SDscan.Audit
import SDscan.Integration.StatementPins

-- @ref LLP 0002.003.001#713-route-b-integration-s6-and-laser-audit-cover-every-proved-image — dscan follows the existing integration boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extend the existing owned audit with full literal closure and receipt counts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms SDscan.Split.Bridge.lexer_dscan_refines
#print axioms SDscan.dscanImage_words_literal
run_cmd do
  SInline.Integration.audit "dscan" `SDscan ``SDscan.Split.Bridge.lexer_dscan_refines
    #[``SDscan.dscanImage_words_literal, ``SDscan.dscanImage_wordCount, ``SDscan.dscanImage_entryOffset_literal, ``SDscan.dscanImage_codeWords_literal, ``SDscan.dscanImage_codeBitmap_literal, ``SDscan.dscanImage_poolOffsets_literal, ``SDscan.dscanImage_frameBytes_literal, ``SDscan.dscanImage_frameAlign_literal]
