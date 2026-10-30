import SInline.Audit
import SInline.Integration.StatementPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extend the existing owned audit with full literal closure and receipt counts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms SInline.lexer_inline_recipe_refines
#print axioms SInline.inlineRecipeImage_words_literal
run_cmd do
  SInline.Integration.audit "inline" `SInline ``SInline.lexer_inline_recipe_refines
    #[``SInline.inlineRecipeImage_words_literal, ``SInline.inlineRecipeImage_wordCount, ``SInline.inlineRecipeImage_entryOffset_literal, ``SInline.inlineRecipeImage_codeWords_literal, ``SInline.inlineRecipeImage_codeBitmap_literal, ``SInline.inlineRecipeImage_poolOffsets_literal, ``SInline.inlineRecipeImage_frameBytes_literal, ``SInline.inlineRecipeImage_frameAlign_literal]
