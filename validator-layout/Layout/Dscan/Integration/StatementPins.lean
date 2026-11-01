import Layout.Dscan.Proved
import Layout.Dscan.Integration.Literal
import SInline.Integration.AuditSupport
import SInline.Integration.LiteralPins

-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — bind the measured v2 image without changing its proof.
namespace Layout.Dscan.Integration
open Lean Elab Command

-- [observed] Structural pins keep the original expressions, including the
-- literal words/map pair; definitional aliases cannot substitute for them.
def imageExpr : Expr :=
  mkApp (mkConst ``Candidate.image)
    (mkApp2 (mkConst ``Candidate.mk) (mkConst ``SliceG.words) (mkConst ``SliceG.map))

private def checkExact (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do throwError "layout statement differs from its frozen expression"

run_cmd do
  checkExact (← getConstInfo ``headline).type (mkConst ``Headline)
  checkExact (← getConstInfo ``layoutImage).value! imageExpr
  SInline.Integration.pinHeadlineExpr ``lexer_layout_dscan_refines imageExpr
  let weakened := mkForall `premise .default (mkConst ``True) (mkConst ``Headline)
  let rejected ← try checkExact weakened (mkConst ``Headline); pure false catch _ => pure true
  unless rejected do throwError "layout universal statement accepted an extra premise"
  logInfo "Layout statement audit: exact universal Headline and literal candidate image"

-- [observed] Pin the universal statement's body, not only its name: a
-- redefinition of `Headline` fails here (Grok, integration review).
open Validator Showcase.FragmentV1 in
example : Headline = (∀ c : Candidate, check c = true → Refines lexerS3 c.image.toArtifact) :=
  rfl

end Layout.Dscan.Integration

run_cmd SInline.Integration.pinLiterals "layout" `Layout.Dscan `layoutImage
