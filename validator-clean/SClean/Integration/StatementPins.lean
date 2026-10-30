import SClean.Headline
import SClean.Integration.Literal
import SInline.Integration.AuditSupport
import SInline.Integration.LiteralPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bind the route-(b) audit to its own unconditional headline and image.
run_cmd SInline.Integration.pinHeadline ``SClean.lexer_clean_refines ``SClean.cleanImage
run_cmd SInline.Integration.pinLiterals "clean" `SClean `cleanImage
