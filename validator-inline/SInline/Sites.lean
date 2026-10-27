import SInline.Substitution
import SInline.Snapshots
import Lean

/-!
[inferred] Quote the actual nine source call sites and their expansion plans.
The quotation is data production; expansion equalities are kernel obligations.
-- @ref LLP 0002.003.001#72-promotion-and-inlining-on-v2-and-the-table-free-control — enumerate all hot helper sites on V2, retaining the canonical pool.
-/
namespace SInline.Sites
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Call where
  caller : Name
  path : List Nat
  destinations : List Name
  callee : Name
  arguments : List CallArg
  site : Site
  deriving Repr

def collect (caller : Name) (path : List Nat) : Stmt → List Call
  | .seq a b => collect caller (path++[0]) a ++ collect caller (path++[1]) b
  | .ite p _ y n => collect caller (path++[0]) p ++ collect caller (path++[2]) y ++ collect caller (path++[3]) n
  | .while p _ _ b => collect caller (path++[1]) p ++ collect caller (path++[3]) b
  | .call dst callee arguments site => [⟨caller,path,dst,callee,arguments,site⟩]
  | _ => []

def selected (callee : Name) : List Call :=
  (collect "scan_line" [] S4Shape.V2.shapeScan.body ++
    collect "lex_spans" [] S4Shape.V2.shapeRoot.body).filter (·.callee == callee)

structure Plan where
  callee : Function
  privatePrefix : String
  aliases : List (Name × Name)
  buffers : List (Name × Name)
  snapshots : List (Name × Expr)
  destinations : List Name
  deriving Repr

def plan (site : Call) : Option Plan := do
  let fn ← S4Shape.V2.shapeProgram.functions.find? (·.name == site.callee)
  if fn.params.length != site.arguments.length then none else Id.run do
    let mut aliases := []
    let mut buffers := []
    let mut snapshots := []
    let mut valid := true
    for (p,a) in fn.params.zip site.arguments do
      match p,a with
      | .value n, .value e => snapshots := snapshots ++ [(s!"$inl/{site.callee}/{n}",e)]
      | .inout ns, .inout actual =>
        if ns.length != actual.length then valid := false
        aliases := aliases ++ ns.zip actual
      | .buffer b, .buffer actual => buffers := buffers ++ [(b.name,actual)]
      | _,_ => valid := false
    if valid then return some ⟨fn,s!"$inl/{site.callee}/",aliases,buffers,snapshots,site.destinations⟩
    else return none

def Plan.name (p : Plan) (n : Name) : Name := (p.aliases.lookup n).getD (p.privatePrefix++n)
def Plan.buffer (p : Plan) (n : Name) : Name := (p.buffers.lookup n).getD n
def Plan.body (p : Plan) : Stmt := Alpha.statement p.name p.buffer p.callee.body
def Plan.code (p : Plan) : Stmt :=
  block (p.snapshots.map (fun (n,e) => Stmt.assign n e) ++ [_root_.returnsTo p.destinations p.body .skip])
def Call.statement (c : Call) : Stmt := .call c.destinations c.callee c.arguments c.site
def Call.expanded (c : Call) : Stmt := _root_.inlineBody S4Shape.V2.shapeProgram.functions c.statement

open Lean in
deriving instance ToExpr for Call
open Lean in
deriving instance ToExpr for Plan

syntax (name := callSnapshot) "inline_sites% " term : term
open Lean Meta Elab Term in
@[term_elab callSnapshot] unsafe def elabCallSnapshot : TermElab := fun stx _ => do
  let computation ← elabTerm stx[1] (some (mkApp (mkConst ``List [.zero]) (mkConst ``Call)))
  return toExpr (← evalExpr (List Call) (mkApp (mkConst ``List [.zero]) (mkConst ``Call)) computation)

syntax (name := planSnapshot) "inline_plan% " term : term
open Lean Meta Elab Term in
@[term_elab planSnapshot] unsafe def elabPlanSnapshot : TermElab := fun stx _ => do
  let site ← elabTerm stx[1] (some (mkConst ``Call))
  let computation := mkApp (mkConst ``plan) site
  let type := mkApp (mkConst ``Option [.zero]) (mkConst ``Plan)
  let some result ← evalExpr (Option Plan) type computation
    | throwError "inline site has no expansion plan"
  return toExpr result

def emitSites : List Call := inline_sites% (selected "emit")
def identSites : List Call := inline_sites% (selected "ident_end")
def punctSites : List Call := inline_sites% (selected "punct")

theorem emit_sites_exact : emitSites = selected "emit" := by snapshot_rfl
theorem ident_sites_exact : identSites = selected "ident_end" := by snapshot_rfl
theorem punct_sites_exact : punctSites = selected "punct" := by snapshot_rfl
theorem emit_sites_count : emitSites.length = 7 := rfl
theorem ident_sites_count : identSites.length = 1 := rfl
theorem punct_sites_count : punctSites.length = 1 := rfl

end SInline.Sites
