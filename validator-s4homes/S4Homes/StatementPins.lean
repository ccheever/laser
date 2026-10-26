import S4Homes.Attempt
import S4Homes.Recipe.Headline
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

private def checkHeadlineType (type : Expr) (image : Expr := canonicalImage) : CommandElabM Unit := do
  let expected := mkApp2 (mkConst ``Showcase.FragmentV1.Refines) canonicalProgram
    (mkApp (mkConst ``Lower.FragmentV1.Image.toArtifact) image)
  unless type == expected do
    throwError "headline type differs from canonical Refines lexerS3 (Image.toArtifact lexerImage)"

def statementPins : CommandElabM Unit := do
  checkHeadlineType (← getConstInfo ``S4Homes.lexer_encoded_refines).type
  checkHeadlineType (← getConstInfo ``S4Homes.Recipe.lexer_encoded_refines).type
    (mkConst ``S4Homes.Recipe.lexerImage)
  logInfo "Statement audit: exact homes and recipe headline types"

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
  let recipe := (← getConstInfo ``S4Homes.Recipe.lexer_encoded_refines).type
  let recipeImage := mkConst ``S4Homes.Recipe.lexerImage
  for (label, original, replacement) in #[
      ("recipe image", recipeImage, canonicalImage),
      ("recipe program", canonicalProgram, mkConst ``LaserFragment.program)] do
    let decoy := recipe.replace fun e => if e == original then some replacement else none
    let rejected ← try checkHeadlineType decoy recipeImage; pure false catch _ => pure true
    unless rejected do throwError "statement regression accepted changed {label}"
  logInfo "Audit regressions: homes/recipe headline program/image substitutions rejected"

end Validator.Lower.FragmentV1.S4Homes.Audit
