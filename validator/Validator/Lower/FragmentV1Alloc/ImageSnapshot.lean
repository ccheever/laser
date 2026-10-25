import Validator.Lower.FragmentV1Alloc.Resolution

/-!
[inferred] Quote candidate image data. Encoding blocks are checked separately;
per-function resolution is kernel checked separately. Native evaluation
constructs data and never supplies a proof.
-- @ref LLP 0002.003#34-producers — literal image data is bound by kernel evaluation.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1 Lean

deriving instance ToExpr for CodeBoundary
deriving instance ToExpr for FragmentV1Machine.PoolOffset
deriving instance ToExpr for FragmentV1Machine.Artifact

def lexerResolutionData : Resolved := lexerResolvedData

syntax (name := imageSnapshot) "lexer_image%" : term

open Meta Elab Term in
@[term_elab imageSnapshot] unsafe def elabImageSnapshot : TermElab := fun _ _ => do
  let computation := mkAppN (mkConst ``layoutSymbolic)
    #[mkConst ``lexerS3, mkConst ``lexerAllocation, mkConst ``lexerSymbolic]
  let type := mkApp2 (mkConst ``Except [0, 0]) (mkConst ``CompileError) (mkConst ``Image)
  let result ← evalExpr (Except CompileError Image) type computation
  let image ← match result with
    | .ok image => pure image
    | .error e => throwError "raw layout candidate failed: {repr e}"
  let nodes := mkApp (mkConst ``Resolved.nodes) (mkConst ``lexerResolutionData)
  let calls := mkApp (mkConst ``Resolved.calls) (mkConst ``lexerResolutionData)
  return mkAppN (mkConst ``Image.mk) #[toExpr image.toArtifact, toExpr image.codeWords,
    toExpr image.frameBytes, toExpr image.frameAlign, mkConst ``lexerAllocation,
    nodes, calls, toExpr image.intentions]

end Validator.Lower.FragmentV1Alloc
