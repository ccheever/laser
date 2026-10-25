import Validator.Lower.FragmentV1Alloc.Statements
import Validator.Lower.FragmentV1Alloc.Manifest
import Lean

/-!
[inferred] Evaluation constructs untrusted candidate data only. Each candidate
is sealed by kernel checking `Eq.refl` against the executable lowerer.
Source controls are projections of the frozen function, rather than copied ASTs.
-- @ref LLP 0002.003#34-producers — split kernel evaluation at function boundaries.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def controlAt : Stmt → List Nat → ControlPoint
  | stmt, [] => .statement stmt
  | .seq first _, 0 :: rest => controlAt first rest
  | .seq _ second, 1 :: rest => controlAt second rest
  | .ite prep _ _ _, 0 :: rest => controlAt prep rest
  | .ite _ c yes no, [1] => .branch c yes no
  | .ite _ _ yes _, 2 :: rest => controlAt yes rest
  | .ite _ _ _ no, 3 :: rest => controlAt no rest
  | .while prep c ann body, [0] => .loopHead prep c ann body
  | .while prep _ _ _, 1 :: rest => controlAt prep rest
  | .while prep c ann body, [2] => .loopTest prep c ann body
  | .while _ _ _ body, 3 :: rest => controlAt body rest
  | .while prep c ann body, [4] => .loopNext prep c ann body
  | .while _ _ ann _, [5] => .loopBreak ann
  | _, _ => .endFunction
termination_by structural stmt => stmt

def nodeControl (fn : Function) (path : List Nat) : ControlPoint := controlAt fn.body path

def continuationAt : Stmt → List Nat → ControlPoint → ControlPoint
  | _, [], outer => outer
  | .seq first second, 0 :: rest, _ => continuationAt first rest (.statement second)
  | .seq _ second, 1 :: rest, outer => continuationAt second rest outer
  | .ite prep c yes no, 0 :: rest, _ => continuationAt prep rest (.branch c yes no)
  | .ite _ _ yes _, 2 :: rest, outer => continuationAt yes rest outer
  | .ite _ _ _ no, 3 :: rest, outer => continuationAt no rest outer
  | .while prep c ann body, 1 :: rest, _ => continuationAt prep rest (.loopTest prep c ann body)
  | .while prep c ann body, 3 :: rest, _ => continuationAt body rest (.loopNext prep c ann body)
  | _, _, outer => outer
termination_by structural stmt => stmt

def callContinuation (fn : Function) (path : List Nat) : ControlPoint :=
  continuationAt fn.body path .endFunction

open Lean in
deriving instance ToExpr for Arm64.Width
open Lean in
deriving instance ToExpr for Arm64.Shift
open Lean in
deriving instance ToExpr for Arm64.Extend
open Lean in
deriving instance ToExpr for Arm64.Operand
open Lean in
deriving instance ToExpr for Arm64.Logic
open Lean in
deriving instance ToExpr for Arm64.MoveWide
open Lean in
deriving instance ToExpr for Arm64.BitOp
open Lean in
deriving instance ToExpr for Arm64.Select
open Lean in
deriving instance ToExpr for Arm64.Size
open Lean in
deriving instance ToExpr for Arm64.Address
open Lean in
deriving instance ToExpr for Arm64.VecLogic
open Lean in
deriving instance ToExpr for Arm64.VecCmp
open Lean in
deriving instance ToExpr for Arm64.Reduction
open Lean in
deriving instance ToExpr for Arm64.Instr
open Lean in
deriving instance ToExpr for Encode.Item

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

syntax (name := loweredSnapshot) "lowered% " term " from " term : term

open Lean Meta Elab Term in
@[term_elab loweredSnapshot] unsafe def elabLoweredSnapshot : TermElab := fun stx _ => do
  let fn ← elabTerm stx[1] (some (mkConst ``Function))
  let fresh ← elabTerm stx[3] (some (mkConst ``Nat))
  let computation := mkAppN (mkConst ``lowerFunctionState)
    #[mkConst ``lexerS3, mkConst ``lexerAllocation, fn, fresh]
  let type := mkApp2 (mkConst ``Except [0, 0]) (mkConst ``CompileError) (mkConst ``BuildState)
  let result ← evalExpr (Except CompileError BuildState) type computation
  let state ← match result with
    | .ok state => pure state
    | .error e => throwError "lowering candidate failed: {repr e}"
  let nodes ← mkListLit (mkConst ``SymbolicNode) (state.nodes.map (quoteNode fn))
  let calls ← mkListLit (mkConst ``SymbolicCall) (state.calls.map (quoteCall fn))
  return mkAppN (mkConst ``BuildState.mk) #[toExpr state.items, nodes, calls, toExpr state.fresh]

open Lean Meta Elab Tactic in
elab "snapshot_rfl" : tactic => do
  let goal ← getMainGoal
  let type ← goal.getType
  let .app (.app (.app (.const ``Eq _) _) _) rhs := type
    | throwError "snapshot_rfl requires an equality"
  let proof ← mkEqRefl rhs
  let name ← withOptions (fun opts => opts.setBool `Elab.async false) do
    mkAuxLemma [] type proof
  goal.assign (mkConst name)
  replaceMainGoal []

end Validator.Lower.FragmentV1Alloc
