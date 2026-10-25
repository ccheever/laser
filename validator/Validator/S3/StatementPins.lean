import Validator.S3
import Lean

/-!
[inferred] The axiom report is meaningful only for the canonical program/image.
Aliases are deliberately rejected even when they reduce to the same object.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep the headline's actual statement fixed.
-/
namespace Validator.S3.Audit
open Lean Elab Command

private def canonicalProgram : Expr := mkConst ``Showcase.FragmentV1.lexerS3
private def canonicalImage : Expr := mkConst ``Lower.FragmentV1Alloc.lexerImage
private def canonicalArtifact : Expr :=
  mkApp (mkConst ``Lower.FragmentV1.Image.toArtifact) canonicalImage

private def checkHeadlineType (type : Expr) : CommandElabM Unit := do
  let expected := mkApp2 (mkConst ``Showcase.FragmentV1.Refines) canonicalProgram canonicalArtifact
  unless type == expected do
    throwError "headline type differs from canonical Refines lexerS3 (Image.toArtifact lexerImage)"

private def checkCorollaryType (type : Expr) : CommandElabM Unit := do
  let machine := mkConst ``S3.lexerMachine
  let imageWords := mkApp (mkConst ``Showcase.FragmentV1.FragmentV1Machine.Artifact.words) canonicalArtifact
  let pins := #[
    (``Showcase.FragmentV1.InputContract, 3, 0, canonicalProgram),
    (``Showcase.FragmentV1.MachineEntry, 8, 1, canonicalProgram),
    (``Showcase.FragmentV1.FragmentV1Machine.ArtifactEntry, 3, 0, canonicalArtifact),
    (``Showcase.FragmentV1.RefinesAt, 6, 1, canonicalProgram),
    (``Showcase.FragmentV1.RefinesAt, 6, 2, machine),
    (``Showcase.FragmentV1.entryStart, 3, 0, canonicalProgram),
    (``Showcase.FragmentV1.run, 3, 0, canonicalProgram),
    (``Showcase.FragmentV1.entryRegions, 2, 0, canonicalProgram),
    (``Showcase.FragmentV1.entryInitialized, 2, 0, canonicalProgram),
    (``Showcase.FragmentV1.FragmentV1Machine.lift, 3, 0, canonicalProgram),
    (``S3.RawRunSafe, 4, 0, canonicalArtifact),
    (``Showcase.FragmentV1.FragmentV1Machine.InsideImage, 3, 0, imageWords)]
  -- Every public corollary must still have the three canonical entry premises.
  for (api, arity, _, _) in pins[:3] do
    unless (type.find? (·.isAppOfArity api arity)).isSome do
      throwError "corollary is missing its canonical {api} premise"
  for (api, arity, index, expected) in pins do
    if (type.find? fun e => e.isAppOfArity api arity && e.getAppArgs[index]! != expected).isSome then
      throwError "corollary substitutes a non-canonical argument of {api}"
  for api in #[``Showcase.FragmentV1.MachineModel.mem,
      ``Showcase.FragmentV1.MachineModel.initialized, ``Showcase.FragmentV1.MachineModel.reg] do
    if (type.find? fun e => e.isAppOfArity api 2 && e.getAppArgs[1]! != machine).isSome then
      throwError "corollary substitutes a non-canonical machine projection"

def statementPins : CommandElabM Unit := do
  checkHeadlineType (← getConstInfo ``S3.lexer_encoded_refines).type
  for name in #[``S3.lexer_encoded_refines_at, ``S3.lexer_arm64_run, ``S3.lexer_abi] do
    checkCorollaryType (← getConstInfo name).type
  logInfo "Statement audit: exact headline type and canonical arguments in all three corollaries"

def statementPinRegressions : CommandElabM Unit := do
  let alias := `Validator.S3.Audit.statementImageAlias
  liftTermElabM do
    addDecl (.defnDecl {
      name := alias
      levelParams := []
      type := (← getConstInfo ``Lower.FragmentV1Alloc.lexerImage).type
      value := canonicalImage
      hints := .abbrev
      safety := .safe })
  for (label, original, replacement) in #[
      ("image", canonicalImage, mkConst alias),
      ("program", canonicalProgram, mkConst ``LaserFragment.program)] do
    let headline := (← getConstInfo ``S3.lexer_encoded_refines).type
    let decoy := headline.replace fun e => if e == original then some replacement else none
    let rejected ← try checkHeadlineType decoy; pure false catch _ => pure true
    unless rejected do throwError "statement regression accepted changed {label}"
    for name in #[``S3.lexer_encoded_refines_at, ``S3.lexer_arm64_run, ``S3.lexer_abi] do
      let type := (← getConstInfo name).type
      let decoy := type.replace fun e => if e == original then some replacement else none
      let rejected ← try checkCorollaryType decoy; pure false catch _ => pure true
      unless rejected do throwError "statement regression accepted changed corollary {label}: {name}"
  logInfo "Audit regressions: headline and corollary program/image substitutions rejected"

end Validator.S3.Audit
