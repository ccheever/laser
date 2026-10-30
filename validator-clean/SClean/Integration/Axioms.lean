import SClean.Audit
import SClean.Integration.StatementPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extend the existing owned audit with full literal closure and receipt counts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms SClean.lexer_clean_refines
#print axioms SClean.cleanImage_words_literal
run_cmd do
  SInline.Integration.audit "clean" `SClean ``SClean.lexer_clean_refines
    #[``SClean.cleanImage_words_literal, ``SClean.cleanImage_wordCount, ``SClean.cleanImage_entryOffset_literal, ``SClean.cleanImage_codeWords_literal, ``SClean.cleanImage_codeBitmap_literal, ``SClean.cleanImage_poolOffsets_literal, ``SClean.cleanImage_frameBytes_literal, ``SClean.cleanImage_frameAlign_literal]
