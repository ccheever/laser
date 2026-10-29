import STune.Headline
import SClean.Headline

/-!
[inferred] Pin the headline's exact type by structural equality, as
`SClean/StatementPins.lean` does, and elaborate the fully qualified proof
term as a second check. A missing headline is an error. Regressions check
that the pin rejects a changed specification, a changed image, and an added
premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prevent a same-name theorem with a weakened statement from satisfying the lane target.
-/
namespace STune.StatementPins
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

example : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3
    STune.tunedImage.toArtifact := STune.lexer_tuned_refines

def tunedConclusion : Expr :=
  mkApp2 (mkConst ``Validator.Showcase.FragmentV1.Refines)
    (mkConst ``Validator.Showcase.FragmentV1.lexerS3)
    (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) (mkConst ``STune.tunedImage))

private def checkHeadlineType (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do
    throwError "headline differs from its exact canonical unconditional type"

run_cmd do
  checkHeadlineType (← getConstInfo ``STune.lexer_tuned_refines).type tunedConclusion
  logInfo "Statement audit: exact unconditional canonical headline type"
  for (original, replacement) in #[
      (mkConst ``Validator.Showcase.FragmentV1.lexerS3, mkConst ``LaserFragment.program),
      (mkConst ``STune.tunedImage, mkConst ``SClean.cleanImage)] do
    let changed := tunedConclusion.replace fun e => if e == original then some replacement else none
    unless changed != tunedConclusion do throwError "regression substitution did not apply"
    let rejected ← try checkHeadlineType changed tunedConclusion; pure false catch _ => pure true
    unless rejected do throwError "headline regression accepted a changed canonical constant"
  let weakened := mkForall `premise .default (mkConst ``True) tunedConclusion
  let rejected ← try checkHeadlineType weakened tunedConclusion; pure false catch _ => pure true
  unless rejected do throwError "headline regression accepted an added premise"
  logInfo "Audit regressions: specification/image substitutions and an added premise rejected"

end STune.StatementPins
