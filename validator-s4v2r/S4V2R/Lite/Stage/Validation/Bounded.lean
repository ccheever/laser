import S4V2R.Lite.Stage.Program
import S4Shape.V2.ValidationSupport
import Validator.Lower.FragmentV1Alloc.Snapshots

/-!
[observed] Validation checks every branch. These lemmas split the existing
checker, without changing its predicate or weakening any clause.
-- @ref LLP 0002.003#34-producers — bound kernel checking of the larger frozen callers.
-/
namespace S4V2R.Lite.Stage.Validation.Bounded
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc Lean
open S4Shape.V2.Validation
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def tag : Stmt → Nat
  | .seq _ _ => 0 | .ite _ _ _ _ => 1 | .while _ _ _ _ => 2 | _ => 3

def child : Stmt → Nat → Stmt
  | .seq a _, 0 => a | .seq _ b, 1 => b
  | .ite p _ _ _, 0 => p | .ite _ _ a _, 1 => a | .ite _ _ _ b, 2 => b
  | .while p _ _ _, 0 => p | .while _ _ _ b, 1 => b
  | _, _ => .skip

def skeleton : Stmt → Stmt
  | .ite _ c _ _ => .ite .skip c .skip .skip
  | .while _ c ann _ => .while .skip c ann .skip
  | _ => .skip

theorem seq_at (s : Stmt) (kind : tag s = 0)
    (first : checkStmt p f d (child s 0) = .ok ())
    (second : checkStmt p f d (child s 1) = .ok ()) :
    checkStmt p f d s = .ok () := by
  cases s <;> simp_all [tag,child,checkStmt,bind,Except.bind,pure,Except.pure]

theorem ite_at (s : Stmt) (kind : tag s = 1)
    (prep : checkStmt p f d (child s 0) = .ok ())
    (yes : checkStmt p f d (child s 1) = .ok ())
    (no : checkStmt p f d (child s 2) = .ok ())
    (head : checkStmt p f d (skeleton s) = .ok ()) :
    checkStmt p f d s = .ok () := by
  cases s <;> simp_all [tag,child,skeleton,checkStmt,bind,Except.bind,pure,Except.pure]

theorem while_at (s : Stmt) (kind : tag s = 2)
    (prep : checkStmt p f d (child s 0) = .ok ())
    (body : checkStmt p f (d+1) (child s 1) = .ok ())
    (head : checkStmt p f d (skeleton s) = .ok ()) :
    checkStmt p f d s = .ok () := by
  cases s <;> simp_all [tag,child,skeleton,checkStmt,bind,Except.bind,pure,Except.pure]

def nodes : Stmt → Nat
  | .seq a b => 1 + nodes a + nodes b
  | .ite p _ a b => 1 + nodes p + nodes a + nodes b
  | .while p _ _ b => 1 + nodes p + nodes b
  | _ => 1

open Lean Meta Elab Term in
private def sealProof (type proof : Lean.Expr) : TermElabM Lean.Expr := do
  let name ← withOptions (fun opts => opts.setBool `Elab.async false) do
    mkAuxLemma [] (← instantiateMVars type) (← instantiateMVars proof)
  return mkConst name

open Lean Meta Elab Term in
private def checked (p f : Lean.Expr) (d : Nat) (s rhs : Lean.Expr) : TermElabM Lean.Expr := do
  let lhs := mkAppN (mkConst ``checkStmt) #[p,f,toExpr d,s]
  sealProof (← mkEq lhs rhs) (← mkEqRefl rhs)

open Lean Meta Elab Term in
private partial def build (p f : Lean.Expr) (d : Nat) (e : Lean.Expr) (s : Stmt)
    (rhs : Lean.Expr) : TermElabM Lean.Expr := do
  if nodes s ≤ 32 then return ← checked p f d e rhs
  let sub (i : Nat) := mkApp2 (mkConst ``child) e (toExpr i)
  let kind := mkApp (mkConst ``tag) e
  let kindProof (n : Nat) : TermElabM Lean.Expr := do
    sealProof (← mkEq kind (toExpr n)) (← mkEqRefl (toExpr n))
  match s with
  | .seq a b =>
    let pa ← build p f d (sub 0) a rhs
    let pb ← build p f d (sub 1) b rhs
    mkAppM ``seq_at #[e,← kindProof 0,pa,pb]
  | .ite prep _ yes no =>
    let pp ← build p f d (sub 0) prep rhs
    let py ← build p f d (sub 1) yes rhs
    let pn ← build p f d (sub 2) no rhs
    let ph ← checked p f d (mkApp (mkConst ``skeleton) e) rhs
    mkAppM ``ite_at #[e,← kindProof 1,pp,py,pn,ph]
  | .while prep _ _ body =>
    let pp ← build p f d (sub 0) prep rhs
    let pb ← build p f (d+1) (sub 1) body rhs
    let ph ← checked p f d (mkApp (mkConst ``skeleton) e) rhs
    mkAppM ``while_at #[e,← kindProof 2,pp,pb,ph]
  | _ => checked p f d e rhs

syntax (name := boundedStmt) "bounded_stmt% " term ", " term ", " term ", " term : term
open Lean Meta Elab Term in
@[term_elab boundedStmt] unsafe def elabBoundedStmt : TermElab := fun stx _ => do
  let p ← elabTerm stx[1] (some (mkConst ``Program))
  let f ← elabTerm stx[3] (some (mkConst ``Frame))
  let d ← elabTerm stx[5] (some (mkConst ``Nat))
  let e ← elabTerm stx[7] (some (mkConst ``Stmt))
  let depth ← evalExpr Nat (mkConst ``Nat) d
  let stmt ← evalExpr Stmt (mkConst ``Stmt) e
  let rhs ← elabTerm (← `((Except.ok () : EvalM Unit))) none
  build p f depth e stmt rhs

deriving instance ToExpr for BufferRole
deriving instance ToExpr for Buffer
deriving instance ToExpr for Binding
deriving instance ToExpr for Frame

syntax (name := staticFrameSnapshot) "static_frame% " term ", " term : term
open Lean Meta Elab Term in
@[term_elab staticFrameSnapshot] unsafe def elabStaticFrame : TermElab := fun stx _ => do
  let p ← elabTerm stx[1] (some (mkConst ``Program))
  let fn ← elabTerm stx[3] (some (mkConst ``Function))
  let computation := mkApp2 (mkConst ``staticFrame) p fn
  let type ← inferType computation
  let result ← evalExpr (Except String Frame) type computation
  match result with
  | .ok f => return toExpr f
  | .error message => throwError "static frame quotation failed: {message}"

def functionHead (p : Program) (fn : Function) (f : Frame) : EvalM Unit := do
  if !distinct (f.buffers.map (·.name)) then throw "duplicate buffer/pool binding"
  if (f.bindings.map (·.decl.name)).any (fun n => f.buffers.any (·.name == n)) then
    throw "scalar/buffer name collision"
  let names := fn.params.flatMap fun param => match param with
    | .value n => [n] | .inout ns => ns | .buffer _ => []
  if !distinct names then throw "duplicate parameter"
  for param in fn.params do
    match param with
    | .value n => discard (f.binding n)
    | .inout ns => discard (rootBindings f ns)
    | .buffer b => discard (p.layout b.layout)

theorem prefix_factor (p : Program) (fn : Function) (f : Frame)
    (frame : staticFrame p fn = .ok f) :
    functionPrefix p fn = (do functionHead p fn f; checkStmt p f 0 fn.body) := by
  simp only [functionPrefix,frame,functionHead,bind_assoc,bind_ite]
  rfl

theorem checked_of_parts (p : Program) (fn : Function) (f : Frame)
    (frame : staticFrame p fn = .ok f)
    (head : functionHead p fn f = .ok ())
    (body : checkStmt p f 0 fn.body = .ok ())
    (dag : checkDAG p (p.functions.length+1) [] fn.name = .ok ()) :
    checkedFunction p fn = .ok () := by
  rw [checkedFunction,prefix_factor p fn f frame,head]
  simpa only [bind,Except.bind,body] using dag

end S4V2R.Lite.Stage.Validation.Bounded
