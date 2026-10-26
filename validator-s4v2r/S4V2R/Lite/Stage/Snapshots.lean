import S4V2R.Lite.Stage.CheckedAllocation
import S4V2R.Lite.Stage.Program
import S4Homes.Compiler
import Validator.Lower.FragmentV1Alloc.Snapshots

-- @ref LLP 0002.003#118-s4-the-route — configured per-function candidate data, sealed by kernel equalities.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean

open Lean Meta Elab Term in
private def quoteNode (fn : Lean.Expr) (node : SymbolicNode) : Lean.Expr :=
  let path := toExpr node.path
  let source := match node.source with
    | .endFunction => mkConst ``ControlPoint.endFunction
    | _ => mkApp2 (mkConst ``nodeControl) fn path
  mkAppN (mkConst ``SymbolicNode.mk) #[toExpr node.function, path, source,
    toExpr node.startLabel, toExpr node.endLabel, toExpr node.returnLabel,
    toExpr node.breakLabel, toExpr node.continueLabel]

open Lean Meta Elab Term in
private def quoteCall (fn : Lean.Expr) (site : SymbolicCall) : Lean.Expr :=
  let path := toExpr site.path
  mkAppN (mkConst ``SymbolicCall.mk) #[toExpr site.caller, toExpr site.callee, path,
    toExpr site.returnLabel, mkApp2 (mkConst ``callContinuation) fn path]

syntax (name := loweredSnapshot) "liter_lowered% " term " from " term : term

open Lean Meta Elab Term in
@[term_elab loweredSnapshot] unsafe def elabLoweredSnapshot : TermElab := fun stx _ => do
  let fn ← elabTerm stx[1] (some (mkConst ``Function))
  let fresh ← elabTerm stx[3] (some (mkConst ``Nat))
  let computation := mkAppN (mkConst ``S4Homes.recipeFunctionState)
    #[mkConst ``atomicWide, mkConst ``program, mkConst ``checkedAllocation, fn, fresh]
  let type := mkApp2 (mkConst ``Except [0, 0]) (mkConst ``CompileError) (mkConst ``BuildState)
  let result ← evalExpr (Except CompileError BuildState) type computation
  let state ← match result with
    | .ok state => pure state
    | .error e => throwError "lowering candidate failed: {repr e}"
  let nodes ← mkListLit (mkConst ``SymbolicNode) (state.nodes.map (quoteNode fn))
  let calls ← mkListLit (mkConst ``SymbolicCall) (state.calls.map (quoteCall fn))
  return mkAppN (mkConst ``BuildState.mk) #[toExpr state.items, nodes, calls, toExpr state.fresh]

end S4V2R.Lite.Stage

