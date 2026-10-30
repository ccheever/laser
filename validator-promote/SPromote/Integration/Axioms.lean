import SPromote.Audit
import SPromote.Integration.StatementPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extend the existing owned audit with full literal closure and receipt counts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms SPromote.lexer_promoted_refines
#print axioms SPromote.promotedImage_words_literal
run_cmd do
  SInline.Integration.audit "promote" `SPromote ``SPromote.lexer_promoted_refines
    #[``SPromote.promotedImage_words_literal, ``SPromote.promotedImage_wordCount, ``SPromote.promotedImage_entryOffset_literal, ``SPromote.promotedImage_codeWords_literal, ``SPromote.promotedImage_codeBitmap_literal, ``SPromote.promotedImage_poolOffsets_literal, ``SPromote.promotedImage_frameBytes_literal, ``SPromote.promotedImage_frameAlign_literal]
