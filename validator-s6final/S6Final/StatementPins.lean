import S6Final.Headlines
import Lean
import Layout.Dscan.Integration.StatementPins

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — reject changed canonical images and added source-completion premises.
namespace S6Final.Audit
open Lean Elab Command

def imagePins : Array (Name × Name) := #[
  (``S6Final.s3_source_refines, ``Validator.Lower.FragmentV1Alloc.lexerImage),
  (``S6Final.s4homes_source_refines, ``Validator.Lower.FragmentV1.S4Homes.lexerImage),
  (``S6Final.s4recipe_source_refines, ``Validator.Lower.FragmentV1.S4Homes.Recipe.lexerImage),
  (``S6Final.s4lite_source_refines, ``S4V2R.Lite.liteRecipeImage),
  (``S6Final.s4v2_source_refines, ``S4V2R.V2.shapeRecipeImage),
  (``S6Final.inline_source_refines, ``SInline.inlineRecipeImage),
  (``S6Final.promote_source_refines, ``SPromote.promotedImage),
  (``S6Final.clean_source_refines, ``SClean.cleanImage),
  (``S6Final.tune_source_refines, ``STune.tunedImage),
  (``S6Final.shape_source_refines, ``SShape.shapedImage),
  (``S6Final.dscan_source_refines, ``SDscan.dscanImage),
  (``S6Final.layout_source_refines, ``Layout.Dscan.layoutImage)]

private def genericType : Expr :=
  mkForall `image .default (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact)
    (mkForall `proved .default
      (mkApp2 (mkConst ``Validator.Showcase.FragmentV1.Refines)
        (mkConst ``Validator.Showcase.FragmentV1.lexerS3) (.bvar 0))
      (mkApp (mkConst ``S6.Root.SourceRefines) (.bvar 1)))

def headlinePins : Array (Name × Expr) :=
  #[( ``S6.source_refines, genericType)] ++ imagePins.map fun (name, image) =>
    (name, mkApp (mkConst ``S6.Root.SourceRefines)
      (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) (mkConst image)))

private def checkType (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do
    throwError "S6 headline differs from its exact canonical type"

-- A real definitional alias exercises constant identity, rather than relying
-- on an undeclared constant to make a conversion-based check fail.
private def imageAlias := S4V2R.V2.shapeRecipeImage

def statementPins : CommandElabM Unit := do
  for (name, expected) in headlinePins do
    checkType (← getConstInfo name).type expected
  logInfo "Statement audit: exact generic S6 type and twelve unconditional canonical image types"

def statementPinRegressions : CommandElabM Unit := do
  for (_, expected) in headlinePins do
    let weakened := mkForall `premise .default (mkConst ``True) expected
    let rejected ← try checkType weakened expected; pure false catch _ => pure true
    unless rejected do throwError "S6 statement regression accepted an added premise"
  for (_, image) in imagePins do
    let expected := mkApp (mkConst ``S6.Root.SourceRefines)
      (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) (mkConst image))
    let changed := expected.replace fun e =>
      if e.isConstOf image then some (mkConst ``imageAlias) else none
    let rejected ← try checkType changed expected; pure false catch _ => pure true
    unless rejected do throwError "S6 statement regression accepted an image alias"
  let changedProgram := genericType.replace fun e =>
    if e.isConstOf ``Validator.Showcase.FragmentV1.lexerS3 then
      some (mkConst ``LaserFragment.program) else none
  let rejected ← try checkType changedProgram genericType; pure false catch _ => pure true
  unless rejected do throwError "S6 statement regression accepted a changed frozen program"
  match genericType with
  | .forallE _ _ body _ =>
    let rejected ← try checkType body genericType; pure false catch _ => pure true
    unless rejected do throwError "S6 statement regression accepted a missing binder"
  | _ => throwError "generic S6 pin must have its image binder"
  logInfo "Audit regressions: S6 added premises, missing binder, program substitution and image aliases rejected"

end S6Final.Audit
