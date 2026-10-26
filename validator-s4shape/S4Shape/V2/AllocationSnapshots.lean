import S4Shape.V2.CompilationData

-- @ref LLP 0002.003#34-producers — quote frames independently of their kernel checks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
deriving instance ToExpr for Home
deriving instance ToExpr for DescriptorHome
deriving instance ToExpr for FunctionFrame
syntax (name := compilationFrameSnapshot) "compilation_frame% " term " at " term : term
open Meta Elab Term in
@[term_elab compilationFrameSnapshot] unsafe def elabCompilationFrame : TermElab := fun stx _ => do
  let fn ← elabTerm stx[1] (some (mkConst ``Function))
  let offset ← elabTerm stx[3] (some (mkConst ``Nat))
  let e := mkApp2 (mkConst ``planFrame) fn offset
  return toExpr (← evalExpr FunctionFrame (mkConst ``FunctionFrame) e)
end S4Shape.V2
