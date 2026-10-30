import SInline.Complete
import SInline.Integration.Literal
import SInline.Integration.AuditSupport
import SInline.Integration.LiteralPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bind the route-(b) audit to its own unconditional headline and image.
run_cmd SInline.Integration.pinHeadline ``SInline.lexer_inline_recipe_refines ``SInline.inlineRecipeImage
run_cmd SInline.Integration.pinLiterals "inline" `SInline `inlineRecipeImage
