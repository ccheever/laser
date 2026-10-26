import S4Shape.V2.CheckedAllocation
import S4Shape.V2.Image
import S4Shape.V2.StaticLayout

/-!
[inferred] Parameterize the existing image literal by allocation and source
lookup. Its numeric code, labels and metadata extents are copied unchanged;
only source controls are reattached to the normal-form program.
-- @ref LLP 0002.003#34-producers — keep the actual image tied to the exact source constructors.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

syntax (name := compilationImageView) "compilation_image_view%" : term
open Meta Elab Term in
@[term_elab compilationImageView] def elabCompilationImageView : TermElab := fun _ _ => do
  let .defnInfo info ← getConstInfo ``S4Shape.V2.shapeImage
    | throwError "expected the existing image literal"
  withLocalDeclD `allocation (mkConst ``AllocationCandidate) fun allocation => do
    let lookupTy := mkForall `name .default (mkConst ``String) (mkConst ``Function)
    withLocalDeclD `lookup lookupTy fun lookup => do
      let args := info.value.getAppArgs
      unless info.value.isAppOf ``Image.mk && args.size == 8 do
        throwError "expected the eight-field image constructor"
      let replaceLookup := fun (value : Lean.Expr) => value.replace fun e =>
        if e.isConstOf ``S4Shape.V2.shapeFunction then some lookup else none
      let original : Lean.Expr := Lean.mkConst ``S4Shape.V2.shapeImage
      let body := Lean.mkAppN (Lean.mkConst ``Image.mk) #[
        mkProj ``Image 0 original, mkProj ``Image 1 original,
        mkProj ``Image 2 original, mkProj ``Image 3 original, allocation,
        replaceLookup args[5]!, replaceLookup args[6]!, mkProj ``Image 7 original]
      return ← mkLambdaFVars #[allocation,lookup] body

def imageFor : AllocationCandidate → (String → Function) → Image := compilation_image_view%

def compilationFunction (name : String) : Function :=
  (compilationProgram.functions.find? (·.name == name)).getD LaserFragment.fn_933

def compilationImage : Image := imageFor checkedAllocation compilationFunction

def compilationResolved : Resolved :=
  ⟨compilationImage.intentions,compilationImage.nodes,compilationImage.calls⟩

theorem image_for_actual : imageFor shapeAllocation shapeFunction = shapeImage := by snapshot_rfl

theorem compilation_image_eq (forms : CallerNormalForms) : shapeImage = compilationImage := by
  have lookup : shapeFunction = compilationFunction :=
    congrArg (fun (p : Program) (name : String) =>
      (p.functions.find? (fun (fn : Function) => fn.name == name)).getD LaserFragment.fn_933) (compilation_program_eq forms)
  have allocation : shapeAllocation = checkedAllocation :=
    (compilation_allocation_eq forms).trans compilation_allocation_plan
  exact image_for_actual.symm.trans
    ((congrArg (fun a => imageFor a shapeFunction) allocation).trans
      (congrArg (imageFor checkedAllocation) lookup))

theorem compilation_resolved_eq (forms : CallerNormalForms) : shapeResolved = compilationResolved := by
  exact congrArg (fun image : Image => (⟨image.intentions,image.nodes,image.calls⟩ : Resolved))
    (compilation_image_eq forms)

end S4Shape.V2
