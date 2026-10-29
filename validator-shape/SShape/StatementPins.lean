import SShape.ImageCheck
import SShape.Headline

/-!
[inferred] Pin the headline's exact type by structural equality, as
`STune/StatementPins.lean` does, and elaborate the fully qualified proof
term as a second check. A missing headline is an error. Regressions check
that the pin rejects a changed specification, a changed image, and an added
premise. The four-row assembly keeps its own exact pin.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prevent a same-name theorem with a weakened statement from satisfying the lane target.
-/
namespace SShape.StatementPins
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

example : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3
    SShape.shapedImage.toArtifact := SShape.lexer_shaped_refines

example : SShape.Split.ControlRow → SShape.Split.SafetyRow →
    SShape.Split.MemoryRow → SShape.Split.ValuesRow →
    Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3
      SShape.shapedImage.toArtifact := SShape.Split.lexer_shaped_refines_of_rows

def shapedConclusion : Expr :=
  mkApp2 (mkConst ``Validator.Showcase.FragmentV1.Refines)
    (mkConst ``Validator.Showcase.FragmentV1.lexerS3)
    (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) (mkConst ``SShape.shapedImage))

def assemblyType : Expr :=
  [(`control,``SShape.Split.ControlRow),(`safety,``SShape.Split.SafetyRow),
   (`memory,``SShape.Split.MemoryRow),(`values,``SShape.Split.ValuesRow)].foldr
    (fun (binder,row) body => mkForall binder .default (mkConst row) body) shapedConclusion

private def checkHeadlineType (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do
    throwError "headline differs from its exact canonical unconditional type"

run_cmd do
  unless (← getConstInfo ``SShape.Split.lexer_shaped_refines_of_rows).type == assemblyType do
    throwError "assembly differs from its exact four-row canonical type"
  checkHeadlineType (← getConstInfo ``SShape.lexer_shaped_refines).type shapedConclusion
  logInfo "Statement audit: exact unconditional canonical headline type and four-row assembly"
  for (original, replacement) in #[
      (mkConst ``Validator.Showcase.FragmentV1.lexerS3, mkConst ``LaserFragment.program),
      (mkConst ``SShape.shapedImage, mkConst ``STune.tunedImage)] do
    let changed := shapedConclusion.replace fun e => if e == original then some replacement else none
    unless changed != shapedConclusion do throwError "regression substitution did not apply"
    let rejected ← try checkHeadlineType changed shapedConclusion; pure false catch _ => pure true
    unless rejected do throwError "headline regression accepted a changed canonical constant"
  let weakened := mkForall `premise .default (mkConst ``True) shapedConclusion
  let rejected ← try checkHeadlineType weakened shapedConclusion; pure false catch _ => pure true
  unless rejected do throwError "headline regression accepted an added premise"
  logInfo "Audit regressions: specification/image substitutions and an added premise rejected"

end SShape.StatementPins
