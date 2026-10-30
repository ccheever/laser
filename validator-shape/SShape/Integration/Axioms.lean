import SShape.Audit
import SShape.Integration.StatementPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extend the existing owned audit with full literal closure and receipt counts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms SShape.lexer_shaped_refines
#print axioms SShape.shapedImage_words_literal
run_cmd do
  SInline.Integration.audit "shape" `SShape ``SShape.lexer_shaped_refines
    #[``SShape.shapedImage_words_literal, ``SShape.shapedImage_wordCount, ``SShape.shapedImage_entryOffset_literal, ``SShape.shapedImage_codeWords_literal, ``SShape.shapedImage_codeBitmap_literal, ``SShape.shapedImage_poolOffsets_literal, ``SShape.shapedImage_frameBytes_literal, ``SShape.shapedImage_frameAlign_literal]
