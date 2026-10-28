import SClean.Results
import SPromote.Headline

/-!
[inferred] Pin the requested declaration's exact type if it exists, and
elaborate the fully qualified proof term as a second check. Absence is an
explicit incomplete result, never a passing headline check.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prevent a same-name theorem with a weakened statement from satisfying the lane target.
-/
namespace SClean.StatementPins
open Lean Elab Command Term Meta
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

example : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3
    SPromote.promotedImage.toArtifact := SPromote.lexer_promoted_refines

run_cmd do
  if (← getEnv).contains `SClean.lexer_clean_refines then
    liftTermElabM do
      let expected ← elabTerm (← `(term| Validator.Showcase.FragmentV1.Refines
        Validator.Showcase.FragmentV1.lexerS3 SClean.cleanImage.toArtifact)) none
      let actual := (← getConstInfo `SClean.lexer_clean_refines).type
      unless ← isDefEq actual expected do
        throwError "headline exact type mismatch: {actual}"
    elabCommand (← `(command| example : Validator.Showcase.FragmentV1.Refines
      Validator.Showcase.FragmentV1.lexerS3 SClean.cleanImage.toArtifact := SClean.lexer_clean_refines))
    logInfo "Headline exact-type comparison and fully qualified statement elaboration: PASS"
  else
    logWarning "SClean.lexer_clean_refines is ABSENT: exact-type headline pin is NOT CHECKED"

end SClean.StatementPins
