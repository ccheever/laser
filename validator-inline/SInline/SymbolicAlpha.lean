import SInline.Cps

/-!
[inferred] A body-level alpha-conversion rule over the existing checked
symbolic executor. Atomic extensions retain their own proof obligations;
structured sequencing, tests, returns and local loop transfers are generic.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — separate syntactic control from primitive effects.
-/
namespace SInline.Alpha
open Validator Showcase.FragmentV1 Hoare.Symbolic

section
variable {env target : Hoare.Symbolic.Env} {names buffers : Name → Name}
variable {lengths targetLengths : Name → EvalM Value}
variable (readMap : ∀ n, Sound (Hoare.Symbolic.read env n) (Hoare.Symbolic.read target (names n)))
variable (lengthMap : ∀ n, Sound (lengths n) (targetLengths (buffers n)))
include readMap lengthMap

mutual
theorem symbolic_eval (e : Expr) : Sound (Hoare.Symbolic.eval env lengths e)
    (Hoare.Symbolic.eval target targetLengths (expr names buffers e)) := by
  cases e with
  | «local» n => exact readMap n
  | lit v => exact .refl _
  | len n => exact lengthMap n
  | unary op sign e => exact (symbolic_eval e).bind (fun _ => .refl _)
  | binary op sign a b => exact (symbolic_eval a).bind (fun _ => (symbolic_eval b).bind (fun _ => .refl _))
  | andThen a b =>
    apply (symbolic_eval a).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact .refl _
    · exact (symbolic_eval b).bind (fun _ => .refl _)
  | orElse a b =>
    apply (symbolic_eval a).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact (symbolic_eval b).bind (fun _ => .refl _)
    · exact .refl _
  | boolNot e => exact (symbolic_eval e).bind (fun _ => .refl _)
  | cast w sign e => exact (symbolic_eval e).bind (fun _ => .refl _)
  | inRange sign e lo hi => exact (symbolic_eval e).bind (fun _ => .refl _)
  | safe op sign a b lo hi => exact (symbolic_eval a).bind (fun _ => (symbolic_eval b).bind (fun _ => .refl _))
  | lane op es => exact (symbolic_evalList es).bind (fun _ => .refl _)
theorem symbolic_evalList (es : List Expr) : Sound (Hoare.Symbolic.evalList env lengths es)
    (Hoare.Symbolic.evalList target targetLengths (exprs names buffers es)) := by
  cases es with
  | nil => exact .refl _
  | cons e es => exact (symbolic_eval e).bind (fun _ => (symbolic_evalList es).bind (fun _ => .refl _))
end
end

def statement (names buffers : Name → Name) (s : Stmt) : Stmt :=
  _root_.mapStmt names buffers (expr names buffers) s

structure ExecutionMap {σ τ : Type}
    (names buffers : Name → Name) (locals targetLocals : List Local)
    (readonly targetReadonly : List Name) (lengths targetLengths : Name → EvalM Value)
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
    (targetAtom : (Hoare.Symbolic.Env × τ) → Stmt → EvalM ((Hoare.Symbolic.Env × τ) × Flow))
    (R : (Hoare.Symbolic.Env × σ) → (Hoare.Symbolic.Env × τ) → Prop) : Prop where
  reads : ∀ s t, R s t → ∀ n, Sound (Hoare.Symbolic.read s.1 n) (Hoare.Symbolic.read t.1 (names n))
  lengths : ∀ n, Sound (lengths n) (targetLengths (buffers n))
  declarations : ∀ n d, locals.find? (·.name == n) = some d →
    ∃ e, targetLocals.find? (·.name == names n) = some e ∧ e.ty = d.ty
  writable : ∀ n, n ∉ readonly → names n ∉ targetReadonly
  assign : ∀ s t n v, R s t → R (((n,v)::s.1),s.2) (((names n,v)::t.1),t.2)
  atomic : ∀ s t stmt s' out, R s t → atom s stmt = .ok (s',out) →
    ∃ t', targetAtom t (statement names buffers stmt) = .ok (t',out) ∧ R s' t'

section
variable {σ τ : Type}
variable {names buffers : Name → Name} {locals targetLocals : List Local}
variable {readonly targetReadonly : List Name} {lengths targetLengths : Name → EvalM Value}
variable {atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow)}
variable {targetAtom : (Hoare.Symbolic.Env × τ) → Stmt → EvalM ((Hoare.Symbolic.Env × τ) × Flow)}
variable {R : (Hoare.Symbolic.Env × σ) → (Hoare.Symbolic.Env × τ) → Prop}

theorem execution (mapping : ExecutionMap names buffers locals targetLocals readonly targetReadonly
    lengths targetLengths atom targetAtom R) (stmt : Stmt)
    (s : Hoare.Symbolic.Env × σ) (t : Hoare.Symbolic.Env × τ)
    (paired : R s t)
    (run : execTrackedControl atom locals readonly lengths s stmt = .ok (s',out)) :
    ∃ t', execTrackedControl targetAtom targetLocals targetReadonly targetLengths t
      (statement names buffers stmt) = .ok (t',out) ∧ R s' t' := by
  induction stmt generalizing s t s' out with
  | skip =>
    cases run
    exact ⟨t,rfl,paired⟩
  | assign n e =>
    obtain ⟨v,hv,run⟩ := bind_ok.mp run
    obtain ⟨decl,hd,run⟩ := bind_ok.mp run
    have found : locals.find? (·.name == n) = some decl := by
      cases h : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
    obtain ⟨targetDecl,targetFound,ty⟩ := mapping.declarations n decl found
    by_cases hr : n ∈ readonly
    · simp [hr] at run
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hr,ht,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
        rcases run with ⟨rfl,rfl⟩
        refine ⟨(((names n,v)::t.1),t.2),?_,mapping.assign s t n v paired⟩
        have value := symbolic_eval (mapping.reads _ t paired) mapping.lengths e v hv
        simp only [statement,_root_.mapStmt,execTrackedControl,value,targetFound,
          Option.toExcept,Bind.bind,Except.bind,ty,ht,mapping.writable n hr,↓reduceIte]
        rfl
      · simp [hr,ht] at run
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,flow⟩,first,run⟩ := bind_ok.mp run
    obtain ⟨targetMiddle,targetFirst,related⟩ := ihl s t paired first
    simp only [statement,_root_.mapStmt,execTrackedControl] at targetFirst ⊢
    rw [targetFirst]
    cases flow with
    | normal =>
      obtain ⟨result,executed,related⟩ := ihr middle targetMiddle related run
      exact ⟨result,executed,related⟩
    | returned vs | breakLoop | continueLoop =>
      cases run
      exact ⟨targetMiddle,rfl,related⟩
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,flow⟩,first,run⟩ := bind_ok.mp run
    cases flow with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      obtain ⟨v,hv,run⟩ := bind_ok.mp run
      obtain ⟨flag,hflag,run⟩ := bind_ok.mp run
      obtain ⟨targetMiddle,targetFirst,related⟩ := ihp s t paired first
      have value := symbolic_eval (mapping.reads middle targetMiddle related) mapping.lengths cond v hv
      have selected : ∃ result,
          execTrackedControl targetAtom targetLocals targetReadonly targetLengths targetMiddle
            (statement names buffers (if flag then yes else no)) = .ok (result,out) ∧ R s' result := by
        cases flag
        · exact ihn middle targetMiddle related run
        · exact ihy middle targetMiddle related run
      obtain ⟨result,executed,related⟩ := selected
      refine ⟨result,?_,related⟩
      simp only [statement,_root_.mapStmt,execTrackedControl] at targetFirst ⊢
      rw [targetFirst]
      simp only [Bind.bind,Except.bind,value,hflag]
      cases flag <;> exact executed
  | guard e site code =>
    obtain ⟨truth,equal⟩ := trackedControl_bool_ok run
    cases equal
    have targetTruth := (symbolic_eval (mapping.reads _ t paired) mapping.lengths e).bind
      (fun _ => .refl _) true truth
    obtain ⟨v,hv,hbool⟩ := bind_ok.mp targetTruth
    refine ⟨t,?_,paired⟩
    simp only [statement,_root_.mapStmt,execTrackedControl,hv,Bind.bind,Except.bind,hbool]
    rfl
  | fact fact =>
    obtain ⟨truth,equal⟩ := trackedControl_bool_ok run
    cases equal
    have targetTruth := (symbolic_eval (mapping.reads _ t paired) mapping.lengths fact.proposition).bind
      (fun _ => .refl _) true truth
    obtain ⟨v,hv,hbool⟩ := bind_ok.mp targetTruth
    refine ⟨t,?_,paired⟩
    simp only [statement,_root_.mapStmt,execTrackedControl,hv,Bind.bind,Except.bind,hbool]
    rfl
  | invariant clause =>
    obtain ⟨truth,equal⟩ := trackedControl_bool_ok run
    cases equal
    have targetTruth := (symbolic_eval (mapping.reads _ t paired) mapping.lengths clause.proposition).bind
      (fun _ => .refl _) true truth
    obtain ⟨v,hv,hbool⟩ := bind_ok.mp targetTruth
    refine ⟨t,?_,paired⟩
    simp only [statement,_root_.mapStmt,execTrackedControl,hv,Bind.bind,Except.bind,hbool]
    rfl
  | ret es =>
    obtain ⟨vs,values,run⟩ := bind_ok.mp run
    cases run
    have targetValues := symbolic_evalList (mapping.reads _ t paired) mapping.lengths es vs values
    refine ⟨t,?_,paired⟩
    simp only [statement,_root_.mapStmt,execTrackedControl]
    rw [← exprs_eq_map,targetValues]
    rfl
  | breakLoop | continueLoop =>
    cases run
    exact ⟨t,rfl,paired⟩
  | _ => exact mapping.atomic s t _ s' out paired run

end
#print axioms execution
end SInline.Alpha
