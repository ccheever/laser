import STune.Audit
import STune.Integration.StatementPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extend the existing owned audit with full literal closure and receipt counts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms STune.lexer_tuned_refines
#print axioms STune.tunedImage_words_literal
run_cmd do
  SInline.Integration.audit "tune" `STune ``STune.lexer_tuned_refines
    #[``STune.tunedImage_words_literal, ``STune.tunedImage_wordCount, ``STune.tunedImage_entryOffset_literal, ``STune.tunedImage_codeWords_literal, ``STune.tunedImage_codeBitmap_literal, ``STune.tunedImage_poolOffsets_literal, ``STune.tunedImage_frameBytes_literal, ``STune.tunedImage_frameAlign_literal]
