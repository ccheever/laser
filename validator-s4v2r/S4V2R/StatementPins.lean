import S4V2R.V2.Assembly
import S4V2R.Lite.Assembly
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — pin the complete conditional assembly types without unfolding canonical constants.
namespace S4V2R.Audit
open Lean Elab Command

private def conclusion (image : Name) : Expr :=
  mkApp2 (mkConst ``Validator.Showcase.FragmentV1.Refines)
    (mkConst ``Validator.Showcase.FragmentV1.lexerS3)
    (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) (mkConst image))

def shapeConclusion : Expr := conclusion ``V2.shapeRecipeImage
def liteConclusion : Expr := conclusion ``Lite.liteRecipeImage

private def shapeConditional : Expr :=
  mkForall `semantic .default (mkConst ``S4Shape.V2.SemanticRows) shapeConclusion

private def liteConditional : Expr :=
  mkForall `scanRows .default (mkConst ``S4Shape.Callee.Lite.ScanRows)
    (mkForall `R .default
      (mkApp2 (mkConst ``S4Shape.Callee.RootRelated)
        (mkConst ``Lite.program) (mkConst ``LaserFragment.fn_935))
      (mkForall `rootRows .default
        (mkApp (mkConst ``S4Shape.Callee.Lite.RootRows) (mkBVar 0)) liteConclusion))

/-- Replace one tuple with `(unconditionalName, shapeConclusion/liteConclusion)`
when its parameter-free theorem exists. Both name and entire type change here. -/
def headlinePins : Array (Name × Expr) := #[
  (``V2.lexer_shape_recipe_refines_of_rows, shapeConditional),
  (``Lite.lexer_lite_recipe_refines_of_rows, liteConditional)]

private def checkHeadlineType (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do
    throwError "headline differs from its exact canonical conditional assembly type"

def statementPins : CommandElabM Unit := do
  for (name, expected) in headlinePins do
    checkHeadlineType (← getConstInfo name).type expected
  logInfo "Statement audit: two exact conditional canonical headline types"

def statementPinRegressions : CommandElabM Unit := do
  for (_, expected) in headlinePins do
    for (original, replacement) in #[
        (mkConst ``Validator.Showcase.FragmentV1.lexerS3, mkConst ``LaserFragment.program),
        (mkConst ``V2.shapeRecipeImage, mkConst ``Lite.liteRecipeImage),
        (mkConst ``Lite.liteRecipeImage, mkConst ``V2.shapeRecipeImage)] do
      let changed := expected.replace fun e => if e == original then some replacement else none
      if changed != expected then
        let rejected ← try checkHeadlineType changed expected; pure false catch _ => pure true
        unless rejected do throwError "headline regression accepted a changed canonical constant"
    -- Dropping a semantic binder must fail even though the conclusion is fixed.
    let .forallE _ _ body _ := expected | throwError "expected conditional headline"
    let rejected ← try checkHeadlineType body expected; pure false catch _ => pure true
    unless rejected do throwError "headline regression accepted a missing semantic premise"
  logInfo "Audit regressions: headline program/image substitutions and missing premises rejected"

end S4V2R.Audit
