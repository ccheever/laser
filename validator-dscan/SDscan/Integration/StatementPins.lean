import SDscan.Split.Bridge.Headline
import SDscan.Integration.Literal
import SInline.Integration.AuditSupport
import SInline.Integration.LiteralPins

-- @ref LLP 0002.003.001#713-route-b-integration-s6-and-laser-audit-cover-every-proved-image — dscan follows the existing integration boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bind the route-(b) audit to its own unconditional headline and image.
run_cmd SInline.Integration.pinHeadline ``SDscan.Split.Bridge.lexer_dscan_refines ``SDscan.dscanImage
run_cmd SInline.Integration.pinLiterals "dscan" `SDscan `dscanImage
