import Validator.Lower.FragmentV1Alloc.Lowered
import Validator.Lower.FragmentV1Alloc.Compiler

/-!
[inferred] Quote raw balanced label trees and per-function resolved metadata.
Only later kernel equalities certify these untrusted candidate values. Raw maps
avoid embedding a proof about the entire previous map in each cached snapshot.
-- @ref LLP 0002.003#34-producers — bound resolution checks by function and cache their data.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1 Lean

private def quoteLabelTree (tree : Std.DTreeMap.Internal.Impl String (fun _ => Nat)) : Lean.Expr :=
  let key := mkConst ``String
  let value := mkLambda `key .default key (mkConst ``Nat)
  match tree with
  | .leaf => mkApp2 (mkConst ``Std.DTreeMap.Internal.Impl.leaf [0, 0]) key value
  | .inner size name offset left right =>
    mkAppN (mkConst ``Std.DTreeMap.Internal.Impl.inner [0, 0])
      #[key, value, toExpr size, toExpr name, toExpr offset, quoteLabelTree left, quoteLabelTree right]

syntax (name := labelsSnapshot) "labels% " term : term
open Meta Elab Term in
@[term_elab labelsSnapshot] unsafe def elabLabelsSnapshot : TermElab := fun stx _ => do
  let type ← elabType (← `(Except CompileError (Labels × Nat)))
  let computation ← elabTerm stx[1] (some type)
  let result ← evalExpr (Except CompileError (Labels × Nat)) type computation
  let (labels, pc) ← match result with
    | .ok value => pure value
    | .error e => throwError "label candidate failed: {repr e}"
  let wrap ← elabTerm (← `(fun (tree : Std.DTreeMap.Internal.Impl String (fun _ => Nat)) =>
    (⟨⟨tree⟩⟩ : Labels))) none
  mkAppM ``Prod.mk #[mkApp wrap (quoteLabelTree labels.inner.inner), toExpr pc]

syntax (name := instructionsSnapshot) "resolved_instructions% " term : term
open Meta Elab Term in
@[term_elab instructionsSnapshot] unsafe def elabInstructionsSnapshot : TermElab := fun stx _ => do
  let type ← elabType (← `(Except CompileError (List Arm64.Instr)))
  let computation ← elabTerm stx[1] (some type)
  let result ← evalExpr (Except CompileError (List Arm64.Instr)) type computation
  match result with
  | .ok instructions => pure (toExpr instructions)
  | .error e => throwError "instruction resolution candidate failed: {repr e}"

syntax (name := nodesSnapshot) "resolved_nodes% " term " from " term : term
open Meta Elab Term in
@[term_elab nodesSnapshot] unsafe def elabNodesSnapshot : TermElab := fun stx _ => do
  let fn ← elabTerm stx[3] (some (mkConst ``Function))
  let type ← elabType (← `(Except CompileError (List NodeBoundary)))
  let computation ← elabTerm stx[1] (some type)
  let result ← evalExpr (Except CompileError (List NodeBoundary)) type computation
  let nodes ← match result with
    | .ok nodes => pure nodes
    | .error e => throwError "node resolution candidate failed: {repr e}"
  let nodes := nodes.map fun node =>
    let path := toExpr node.path
    let source := match node.source with
      | .endFunction => mkConst ``ControlPoint.endFunction
      | _ => mkApp2 (mkConst ``nodeControl) fn path
    let code := mkAppN (mkConst ``CodeBoundary.mk) #[toExpr node.code.startByte,
      toExpr node.code.wordLength, toExpr node.code.returnByte, toExpr node.code.breakByte,
      toExpr node.code.continueByte]
    mkAppN (mkConst ``NodeBoundary.mk) #[toExpr node.function, path, source, code]
  mkListLit (mkConst ``NodeBoundary) nodes

syntax (name := callsSnapshot) "resolved_calls% " term " from " term : term
open Meta Elab Term in
@[term_elab callsSnapshot] unsafe def elabCallsSnapshot : TermElab := fun stx _ => do
  let fn ← elabTerm stx[3] (some (mkConst ``Function))
  let type ← elabType (← `(Except CompileError (List CallBoundary)))
  let computation ← elabTerm stx[1] (some type)
  let result ← evalExpr (Except CompileError (List CallBoundary)) type computation
  let calls ← match result with
    | .ok calls => pure calls
    | .error e => throwError "call resolution candidate failed: {repr e}"
  let calls := calls.map fun site =>
    let path := toExpr site.path
    mkAppN (mkConst ``CallBoundary.mk) #[toExpr site.caller, toExpr site.callee, path,
      toExpr site.returnByte, mkApp2 (mkConst ``callContinuation) fn path]
  mkListLit (mkConst ``CallBoundary) calls

end Validator.Lower.FragmentV1Alloc
