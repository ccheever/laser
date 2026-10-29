import SShape.ImageCheck

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — pin the exact conditional assembly while the universal rows remain open.
namespace SShape.StatementPins
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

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

run_cmd do
  unless (← getConstInfo ``SShape.Split.lexer_shaped_refines_of_rows).type == assemblyType do
    throwError "assembly differs from its exact four-row canonical type"
  let weakened := mkForall `extra .default (mkConst ``True) assemblyType
  unless weakened != assemblyType do throwError "added-premise regression failed"
  let changed := assemblyType.replace fun e =>
    if e == mkConst ``SShape.shapedImage then some (mkConst ``STune.tunedImage) else none
  unless changed != assemblyType do throwError "changed-image regression failed"
  logInfo "Shape statement pin: exact four-row assembly; changed-image and added-premise regressions rejected"

end SShape.StatementPins
