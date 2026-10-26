import S4Homes.Attempt
import Lean

/-!
[inferred] The axiom report is meaningful only for the canonical program/image.
Aliases are deliberately rejected even when they reduce to the same object.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep the headline's actual statement fixed.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Audit
open Lean Elab Command

private def canonicalProgram : Expr := mkConst ``Showcase.FragmentV1.lexerS3
private def canonicalImage : Expr := mkConst ``S4Homes.lexerImage
private def canonicalArtifact : Expr :=
  mkApp (mkConst ``Lower.FragmentV1.Image.toArtifact) canonicalImage

private def checkHeadlineType (type : Expr) : CommandElabM Unit := do
  let expected := mkApp2 (mkConst ``Showcase.FragmentV1.Refines) canonicalProgram canonicalArtifact
  unless type == expected do
    throwError "headline type differs from canonical Refines lexerS3 (Image.toArtifact lexerImage)"

def statementPins : CommandElabM Unit := do
  checkHeadlineType (← getConstInfo ``S4Homes.lexer_encoded_refines).type
  logInfo "Statement audit: exact S4 headline type"

def statementPinRegressions : CommandElabM Unit := do
  let alias := `Validator.Lower.FragmentV1.S4Homes.Audit.statementImageAlias
  liftTermElabM do
    addDecl (.defnDecl {
      name := alias
      levelParams := []
      type := (← getConstInfo ``S4Homes.lexerImage).type
      value := canonicalImage
      hints := .abbrev
      safety := .safe })
  for (label, original, replacement) in #[
      ("image", canonicalImage, mkConst alias),
      ("program", canonicalProgram, mkConst ``LaserFragment.program)] do
    let headline := (← getConstInfo ``S4Homes.lexer_encoded_refines).type
    let decoy := headline.replace fun e => if e == original then some replacement else none
    let rejected ← try checkHeadlineType decoy; pure false catch _ => pure true
    unless rejected do throwError "statement regression accepted changed {label}"
  logInfo "Audit regressions: headline program/image substitutions rejected"

end Validator.Lower.FragmentV1.S4Homes.Audit
