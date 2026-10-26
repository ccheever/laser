import S4Shape.Functions
import Validator.Lower.FragmentV1Alloc.ImageSnapshot

/-!
[observed] Candidate data only, following S3's ImageSnapshot pattern. No native
execution supplies a proof. The separate compilation row must kernel-check
function lowering, label resolution, bounded encoding blocks and placement.
-- @ref LLP 0002.003#34-producers — quote untrusted image data without monolithic kernel compilation.
-/
namespace S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeAllocation : AllocationCandidate := plan shapeProgram

def shapeFunction (name : String) : Function :=
  (shapeProgram.functions.find? (·.name == name)).getD LaserFragment.fn_933

syntax (name := shapeImageSnapshot) "shape_image%" : term

open Meta Elab Term in
@[term_elab shapeImageSnapshot] unsafe def elabShapeImage : TermElab := fun _ _ => do
  let computation := mkAppN (mkConst ``emitImageRaw)
    #[mkConst ``shapeProgram, mkConst ``shapeAllocation]
  let type := mkApp2 (mkConst ``Except [0, 0]) (mkConst ``CompileError) (mkConst ``Image)
  let result ← evalExpr (Except CompileError Image) type computation
  let image ← match result with
    | .ok image => pure image
    | .error e => throwError "shape raw layout failed: {repr e}"
  let nodes := image.nodes.map fun node =>
    let fn := mkApp (mkConst ``shapeFunction) (toExpr node.function)
    let source := match node.source with
      | .endFunction => mkConst ``ControlPoint.endFunction
      | _ => mkApp2 (mkConst ``nodeControl) fn (toExpr node.path)
    mkAppN (mkConst ``NodeBoundary.mk) #[toExpr node.function, toExpr node.path, source, toExpr node.code]
  let calls := image.calls.map fun site =>
    let fn := mkApp (mkConst ``shapeFunction) (toExpr site.caller)
    mkAppN (mkConst ``CallBoundary.mk) #[toExpr site.caller, toExpr site.callee,
      toExpr site.path, toExpr site.returnByte,
      mkApp2 (mkConst ``callContinuation) fn (toExpr site.path)]
  return mkAppN (mkConst ``Image.mk) #[toExpr image.toArtifact, toExpr image.codeWords,
    toExpr image.frameBytes, toExpr image.frameAlign, mkConst ``shapeAllocation,
    ← mkListLit (mkConst ``NodeBoundary) nodes, ← mkListLit (mkConst ``CallBoundary) calls,
    toExpr image.intentions]

def shapeImage : Image := shape_image%

theorem image_allocation : shapeImage.allocation = shapeAllocation := rfl

theorem image_pool_names : shapeImage.poolOffsets.map (·.name) =
    ["$threshold", "$shapeClassTable", "$shapeLetterTable"] := by snapshot_rfl

end S4Shape
