import SInline.Expression
import Validator.Showcase.FragmentV1Rules.TrackedControl

/-!
[inferred] The selected helpers have zero or one result and no return inside
a loop. The atomic extension represents complete loops/calls; it must not
return from this enclosing function. Break and continue remain scope-local.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — eliminate local returns without consuming caller control.
-/
namespace SInline.Cps
open Validator Showcase.FragmentV1 Hoare.Symbolic
variable {σ : Type}

def supported (arity : Nat) : Stmt → Prop
  | .seq a b => supported arity a ∧ supported arity b
  | .ite _ _ y n => supported arity y ∧ supported arity n
  | .ret es => es.length = arity ∧ arity ≤ 1
  | _ => True

def decideSupported (arity : Nat) (stmt : Stmt) : Decidable (supported arity stmt) := by
  cases stmt with
  | seq a b => exact @instDecidableAnd _ _ (decideSupported arity a) (decideSupported arity b)
  | ite _ _ y n => exact @instDecidableAnd _ _ (decideSupported arity y) (decideSupported arity n)
  | ret es => exact inferInstanceAs (Decidable (es.length = arity ∧ arity ≤ 1))
  | _ => exact isTrue trivial

instance (arity : Nat) (stmt : Stmt) : Decidable (supported arity stmt) := decideSupported arity stmt

def writeResults (locals : List Local) (readonly : List Name)
    (env : Hoare.Symbolic.Env) : List Name → List Value → EvalM Hoare.Symbolic.Env
  | [], [] => .ok env
  | n :: ns, v :: vs => do
    let decl ← (locals.find? (·.name == n)).toExcept "symbolic undeclared destination"
    if n ∈ readonly then throw "symbolic assignment to protected parameter"
    else if decl.ty.accepts v then writeResults locals readonly ((n,v)::env) ns vs
    else throw "symbolic assignment type mismatch"
  | _, _ => .error "inline result arity"

def finish (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (dst : List Name) (k : Stmt) (env : Hoare.Symbolic.Env × σ) : Flow → EvalM ((Hoare.Symbolic.Env × σ) × Flow)
  | .normal => execTrackedControl atom locals readonly lengths env k
  | .returned vs => do pure ((← writeResults locals readonly env.1 dst vs, env.2), .normal)
  | .breakLoop => .ok (env, .breakLoop)
  | .continueLoop => .ok (env, .continueLoop)

section
variable (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
variable (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
variable (dst : List Name)

private theorem seq_normal (s k : Stmt) (env : Hoare.Symbolic.Env × σ)
    (normal : ∀ env' vs, execTrackedControl atom locals readonly lengths env s ≠ .ok (env',.returned vs)) :
    execTrackedControl atom locals readonly lengths env (.seq s k) =
      (execTrackedControl atom locals readonly lengths env s >>= fun (env', out) =>
        finish atom locals readonly lengths dst k env' out) := by
  simp only [execTrackedControl]
  cases h : execTrackedControl atom locals readonly lengths env s with
  | error message => rfl
  | ok result =>
    rcases result with ⟨env',out⟩
    cases out with
    | returned vs => exact False.elim (normal env' vs h)
    | normal | breakLoop | continueLoop => rfl

private theorem no_return_simple (s : Stmt)
    (simple : match s with | .seq .. | .ite .. | .ret .. => False | _ => True)
    (atomic : ∀ env stmt env' vs, atom env stmt ≠ .ok (env',.returned vs))
    (env env' : Hoare.Symbolic.Env × σ) (vs : List Value) :
    execTrackedControl atom locals readonly lengths env s ≠ .ok (env',.returned vs) := by
  cases s <;> try {cases simple}
  case skip => intro h; cases h
  case assign n e =>
    intro h
    obtain ⟨v,hv,h⟩ := bind_ok.mp h
    obtain ⟨decl,hd,h⟩ := bind_ok.mp h
    by_cases hr : n ∈ readonly
    · simp [hr] at h
    · by_cases ht : decl.ty.accepts v = true <;>
        simp [hr,ht,Pure.pure,Except.pure] at h
  case guard e site code =>
    intro h
    obtain ⟨_,eq⟩ := trackedControl_bool_ok h
    cases eq
  case fact fact =>
    intro h
    obtain ⟨_,eq⟩ := trackedControl_bool_ok h
    cases eq
  case invariant clause =>
    intro h
    obtain ⟨_,eq⟩ := trackedControl_bool_ok h
    cases eq
  case breakLoop => intro h; cases h
  case continueLoop => intro h; cases h
  all_goals exact atomic _ _ _ _

/-- One algebraic proof covers every return site. The existing soundness
theorem for execTrackedControl turns successful evaluations into real checked paths.
The atomic premise covers loops' internal breaks while forbidding an escaping
callee return, exactly the selected helpers' restriction. -/
theorem returnsTo_correct (s k : Stmt) (env : Hoare.Symbolic.Env × σ)
    (arity : dst.length ≤ 1) (support : supported dst.length s)
    (atomic : ∀ env stmt env' vs, atom env stmt ≠ .ok (env',.returned vs)) :
    execTrackedControl atom locals readonly lengths env (_root_.returnsTo dst s k) =
      (execTrackedControl atom locals readonly lengths env s >>= fun (env',out) =>
        finish atom locals readonly lengths dst k env' out) := by
  induction s generalizing k env with
  | seq a b iha ihb =>
    simp only [supported] at support
    simp only [_root_.returnsTo]
    rw [iha _ _ support.1]
    simp only [execTrackedControl]
    cases h : execTrackedControl atom locals readonly lengths env a with
    | error message => rfl
    | ok result =>
      rcases result with ⟨env',out⟩
      cases out with
      | normal => exact ihb k env' support.2
      | returned vs | breakLoop | continueLoop => rfl
  | ite prep cond yes no ihp ihy ihn =>
    simp only [supported] at support
    simp only [_root_.returnsTo,execTrackedControl]
    cases hp : execTrackedControl atom locals readonly lengths env prep with
    | error message => rfl
    | ok result =>
      rcases result with ⟨env',out⟩
      simp only [Bind.bind,Except.bind]
      cases out with
      | returned vs | breakLoop | continueLoop => rfl
      | normal =>
        cases hv : Hoare.Symbolic.eval env'.1 lengths cond with
        | error message => simp only [Bind.bind,Except.bind]
        | ok v =>
          simp only [Bind.bind,Except.bind]
          cases hb : v.asBool with
          | error message => simp only [Bind.bind,Except.bind]
          | ok flag =>
            simp only [Bind.bind,Except.bind]
            cases flag <;> simp only [Bool.false_eq_true,↓reduceIte]
            · exact ihn k env' support.2
            · exact ihy k env' support.1
  | ret es =>
    simp only [supported] at support
    cases dst with
    | nil =>
      have empty : es = [] := List.length_eq_zero_iff.mp support.1
      subst es
      rfl
    | cons n ns =>
      have empty : ns = [] := by
        apply List.length_eq_zero_iff.mp
        simp only [List.length_cons] at arity
        omega
      subst ns
      cases es with
      | nil => simp at support
      | cons e es =>
        have empty : es = [] := by
          apply List.length_eq_zero_iff.mp
          simp only [List.length_cons] at support
          omega
        subst es
        simp only [_root_.returnsTo,block,List.zip_cons_cons,List.zip_nil_left,List.map_cons,
          List.map_nil,List.foldr_cons,List.foldr_nil,execTrackedControl,Hoare.Symbolic.evalList,
          finish,writeResults]
        cases he : Hoare.Symbolic.eval env.1 lengths e with
        | error message => simp only [Bind.bind,Except.bind]
        | ok v =>
          simp only [Bind.bind,Except.bind]
          cases hd : locals.find? (·.name == n) with
          | none => simp [Option.toExcept,writeResults,hd,Bind.bind,Except.bind,Pure.pure,Except.pure]
          | some decl =>
            by_cases hr : n ∈ readonly
            · simp [hr,Option.toExcept,writeResults,hd,Bind.bind,Except.bind,Pure.pure,Except.pure]; rfl
            · by_cases ht : decl.ty.accepts v
              · simp [hr,ht,Option.toExcept,writeResults,hd,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl
              · simp [hr,ht,Option.toExcept,writeResults,hd,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl
  | _ =>
    exact seq_normal atom locals readonly lengths dst _ k env
      (no_return_simple atom locals readonly lengths _ (by trivial) atomic env)

end
#print axioms returnsTo_correct
end SInline.Cps
