import SPromote.Headline
import Lean

/-!
[observed] Both promotion reviews (Grok and Sol, 2026-10-28) noted that
`SPromote/Audit.lean` checks only that the headline's name exists. This module
pins its exact type, with no premises, by the pattern of
`S4V2R/StatementPins.lean`, and checks that the pin rejects a changed
specification, a different image, or an added premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — pin the complete unconditional headline type without unfolding canonical constants.
-/
namespace SPromote.Audit
open Lean Elab Command

def promotedConclusion : Expr :=
  mkApp2 (mkConst ``Validator.Showcase.FragmentV1.Refines)
    (mkConst ``Validator.Showcase.FragmentV1.lexerS3)
    (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) (mkConst ``SPromote.promotedImage))

private def checkHeadlineType (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do
    throwError "headline differs from its exact canonical unconditional type"

run_cmd do
  checkHeadlineType (← getConstInfo ``SPromote.lexer_promoted_refines).type promotedConclusion
  logInfo "Statement audit: exact unconditional canonical headline type"
  for (original, replacement) in #[
      (mkConst ``Validator.Showcase.FragmentV1.lexerS3, mkConst ``LaserFragment.program),
      (mkConst ``SPromote.promotedImage, mkConst ``SInline.inlineRecipeImage)] do
    let changed := promotedConclusion.replace fun e => if e == original then some replacement else none
    unless changed != promotedConclusion do throwError "regression substitution did not apply"
    let rejected ← try checkHeadlineType changed promotedConclusion; pure false catch _ => pure true
    unless rejected do throwError "headline regression accepted a changed canonical constant"
  let weakened := mkForall `premise .default (mkConst ``True) promotedConclusion
  let rejected ← try checkHeadlineType weakened promotedConclusion; pure false catch _ => pure true
  unless rejected do throwError "headline regression accepted an added premise"
  logInfo "Audit regressions: specification/image substitutions and an added premise rejected"

end SPromote.Audit
