import CheckCost.Contract.Parts
import Init.Data.List.Monadic

-- @ref LLP 0010.002#2-choices — change evaluation units, preserve the original validator.
namespace CheckCost.Contract
open Validator.Showcase.FragmentV1
set_option maxRecDepth 65536
set_option maxHeartbeats 0


@[simp] theorem pure_eq {α : Type} (x : α) : (pure x : EvalM α) = .ok x := rfl
@[simp] theorem ok_bind {α β : Type} (x : α) (f : α → EvalM β) :
    ((Except.ok x : EvalM α) >>= f) = f x := rfl
@[simp] theorem throw_bind {α β : Type} (e : String) (f : α → EvalM β) :
    ((throw e : EvalM α) >>= f) = throw e := rfl
@[simp] theorem bind_if {α β : Type} (q : Prop) [Decidable q]
    (a b : EvalM α) (f : α → EvalM β) :
    ((if q then a else b) >>= f) = (if q then a >>= f else b >>= f) := by
  split <;> rfl


def bindingStep (bs : List Binding) (di : Local × Nat) : List Binding :=
  let (d, i) := di
  let root := match bs.find? (fun b => b.decl.root == d.root) with
    | some b => b.root
    | none => 0 + i
  bs ++ [⟨d, 0 + i, root⟩]

def frameOf (p : Program) (fn : Function) (bs : List Binding) : Frame :=
  { function := fn.name, bindings := bs, results := fn.results,
    buffers := (fn.params.filterMap fun param => match param with
      | .buffer b => some (Buffer.mk b.name b.name .tokens 0 0 b.layout b.writable)
      | _ => none) ++
      p.constants.map (fun c => Buffer.mk c.name c.name .constant 0 c.bytes.length "u8" false) }

theorem staticFrame_eq_of (p : Program) (fn : Function) (bs : List Binding)
    (hd : distinct (fn.locals.map (·.name)) = true)
    (hl : fn.locals.all (·.ty.valid) = true) (hr : fn.results.all Ty.valid = true)
    (hb : fn.locals.zipIdx.foldl bindingStep [] = bs) :
    staticFrame p fn = .ok (frameOf p fn bs) := by
  unfold bindingStep at hb
  simp [staticFrame, allocateFrame, frameOf, hd, hl, hr]
  constructor
  · apply Eq.trans ?_ hb
    apply congrArg (fun step : List Binding → Local × Nat → List Binding =>
      fn.locals.zipIdx.foldl step [])
    funext acc di
    rcases di with ⟨decl, i⟩
    cases h : acc.find? (fun b : Binding => b.decl.root == decl.root) <;> simp [h]
  · rfl

def oneFunction (p : Program) (fn : Function) : EvalM Unit := do
  let f ← staticFrame p fn
  preflight p fn f
  checkStmt p f 0 fn.body
  dagPart p fn

theorem validate_eq_parts (p : Program) :
    p.validate = (do header p; for fn in p.functions do oneFunction p fn) := by
  simp only [Program.validate, header, oneFunction, preflight, dagPart, bind_assoc, pure_eq, ok_bind, bind_if, throw_bind]
  rfl

theorem oneFunction_ok (p : Program) (fn : Function) (f : Frame)
    (hf : staticFrame p fn = .ok f) (hp : preflight p fn f = .ok ())
    (hs : checkStmt p f 0 fn.body = .ok ()) (hd : dagPart p fn = .ok ()) :
    oneFunction p fn = .ok () := by
  simp only [oneFunction, hf, hp, hs, hd, ok_bind]

theorem runAll_ok {α : Type} (xs : List α) (action : α → EvalM Unit)
    (h : ∀ a ∈ xs, action a = .ok ()) :
    (do for a in xs do action a : EvalM Unit) = .ok () := by
  induction xs with
  | nil => rfl
  | cons a xs ih =>
    have ha := h a (by simp)
    have ht : ∀ x ∈ xs, action x = .ok () := fun x hx => h x (by simp [hx])
    simpa only [List.forIn_cons, ha, ok_bind, pure_eq] using ih ht

theorem validate_ok (p : Program) (hh : header p = .ok ())
    (hf : ∀ fn ∈ p.functions, oneFunction p fn = .ok ()) : p.validate = .ok () := by
  rw [validate_eq_parts]
  simpa only [hh, ok_bind] using runAll_ok p.functions (oneFunction p) hf

theorem seq_ok (p : Program) (f : Frame) (d : Nat) (a b : Stmt)
    (ha : checkStmt p f d a = .ok ()) (hb : checkStmt p f d b = .ok ()) :
    checkStmt p f d (.seq a b) = .ok () := by
  simp only [checkStmt, ha, hb, ok_bind, pure_eq]

theorem ite_ok (p : Program) (f : Frame) (d : Nat) (prep : Stmt) (cond : Expr) (yes no : Stmt)
    (hp : checkStmt p f d prep = .ok ()) (hy : checkStmt p f d yes = .ok ())
    (hn : checkStmt p f d no = .ok ())
    (hs : checkStmt p f d (.ite .skip cond .skip .skip) = .ok ()) :
    checkStmt p f d (.ite prep cond yes no) = .ok () := by
  simpa only [checkStmt, hp, hy, hn, ok_bind, pure_eq] using hs

theorem while_ok (p : Program) (f : Frame) (d : Nat) (prep : Stmt) (cond : Expr)
    (ann : LoopAnn) (body : Stmt) (hp : checkStmt p f d prep = .ok ())
    (hb : checkStmt p f (d+1) body = .ok ())
    (hs : checkStmt p f d (.while .skip cond ann .skip) = .ok ()) :
    checkStmt p f d (.while prep cond ann body) = .ok () := by
  simpa only [checkStmt, hp, hb, ok_bind, pure_eq] using hs


def callTail (caller : Frame) (fn : Function) (callee : Frame)
    (dst : List Name) (args : List CallArg) : EvalM Unit := do
  if !distinct dst || dst.length != fn.results.length then throw "static call result arity"
  let targets ← dst.mapM caller.binding
  for (b, ty) in targets.zip fn.results do requireShape b.decl.ty ty
  let callee := { callee with buffers := callee.buffers.filter (·.role == .constant) }
  discard (staticArgs caller { callee, state := { mem := fun _ => 0, initialized := fun _ => false } }
    fn.params args)

theorem call_eq (p : Program) (f : Frame) (d : Nat) (dst : List Name) (name : Name)
    (args : List CallArg) (site : Site) (fn : Function) (callee : Frame)
    (hl : p.function name = .ok fn) (hf : staticFrame p fn = .ok callee) :
    checkStmt p f d (.call dst name args site) = callTail f fn callee dst args := by
  simp only [checkStmt, callTail, hl, hf, ok_bind]

end CheckCost.Contract
