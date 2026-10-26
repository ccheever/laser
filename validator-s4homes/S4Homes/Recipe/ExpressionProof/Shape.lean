import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Inputs

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Shape.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] The certificate's lightweight type lookup agrees with successful
source evaluation in a related frame, including short-circuit expressions
whose unchosen arm need not itself evaluate successfully.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — recipe widths come from actual scalar values.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1
open FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

@[local simp] theorem width_beq (a b : Width) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl
@[local simp] theorem binop_beq (a b : BinOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl
@[local simp] theorem unop_beq (a b : UnOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

theorem accepts_integer (w : Width) (sign : Signedness) (kind : SourceKind) (value : Value)
    (h : (Ty.int w sign kind).accepts value = true) : ∃ bits, value = .bits w bits := by
  cases value with
  | bool b => simp [Ty.accepts] at h
  | lane128 b => simp [Ty.accepts] at h
  | bits w' bits =>
    have same : w = w' := by simpa [Ty.accepts] using h
    subst w'
    exact ⟨bits,rfl⟩

theorem bind_success (action : Except ε α) (next : α → Except ε β) (value : β)
    (h : (action >>= next) = .ok value) : ∃ input, action = .ok input ∧ next input = .ok value := by
  cases action with
  | error e => cases h
  | ok input => exact ⟨input,rfl,h⟩

theorem bool_success (value : Value) (b : Bool) (h : value.asBool = .ok b) : value = .bool b := by
  cases value <;> simp_all [Value.asBool, pure, Except.pure]

private def compares : BinOp → Bool
  | .eq | .ne | .lt | .le | .gt | .ge => true
  | _ => false

private theorem binary_boolean (op : BinOp) (sign : Signedness) (a b value : Value)
    (hc : compares op = true) (h : evalBinary op sign a b = .ok value) : Ty.bool.accepts value = true := by
  cases a <;> cases b <;> cases op <;> simp only [compares] at hc
  all_goals first | contradiction | skip
  all_goals simp only [evalBinary, binop_beq, decide_true, decide_false, Bool.false_or,
    Bool.true_or, ite_true, ite_false, bind, Except.bind, pure, Except.pure] at h
  all_goals repeat' first | (split at h) | contradiction | (cases h; rfl)

private theorem binary_integer (op : BinOp) (sign : Signedness) (w : Width)
    (bits : BitVec w.bits) (b value : Value) (hc : compares op = false)
    (h : evalBinary op sign (.bits w bits) b = .ok value) : (Ty.int w sign).accepts value = true := by
  cases b <;> cases op <;> simp only [compares] at hc
  all_goals first | contradiction | skip
  all_goals simp only [evalBinary, binop_beq, decide_true, decide_false, Bool.false_or,
    Bool.true_or, ite_true, ite_false, bind, Except.bind, pure, Except.pure] at h
  all_goals repeat' first | (split at h) | contradiction | (cases h; simp [Ty.accepts])

/-- Successful source evaluation has the width/shape selected by the actual
certificate lookup, without assuming that the expression occurs in the program. -/
theorem type_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (expr : Expr) (ty : Ty) (value : Value)
    (ht : Certificate.expressionType ctx expr = .ok ty)
    (he : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value) : ty.accepts value = true := by
  cases expr with
  | «local» name =>
    cases hh : contextHome ctx name with
    | error e => simp [Certificate.expressionType, hh, bind, Except.bind] at ht
    | ok home =>
      have same : home.ty = ty := by simpa [Certificate.expressionType, hh, bind, Except.bind, pure, Except.pure] using ht
      subst ty
      exact (local_input p candidate image h a ir s ctx name value home hc hd hh he).2.1
  | lit literal =>
    have same : literal = value := Except.ok.inj he
    subst value
    cases literal <;> simp only [Certificate.expressionType, Except.ok.injEq] at ht
    all_goals first | contradiction | (subst ty; simp [Ty.accepts])
  | len name =>
    have same : ty = .int .w64 .unsigned .size := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨buffer, hb, hvalue⟩ := bind_success _ _ _ he
    split at hvalue
    · cases hvalue; rfl
    · cases hvalue
  | unary op sign arg =>
    cases htype : Certificate.expressionType ctx arg with
    | error e => simp [Certificate.expressionType, htype, bind, Except.bind] at ht
    | ok argType =>
      cases argType with
      | bool | lane128 => simp [Certificate.expressionType, htype, bind, Except.bind] at ht
      | int w sourceSign kind =>
        simp only [Showcase.FragmentV1.eval] at he
        obtain ⟨argValue, harg, hvalue⟩ := bind_success _ _ _ he
        obtain ⟨bits,rfl⟩ := accepts_integer w sourceSign kind argValue (type_correct p candidate image h a ir s ctx hc hd arg _ _ htype harg)
        cases op <;>
          simp_all [Certificate.expressionType, evalUnary, Ty.accepts, pure, Except.pure, bind, Except.bind]
        all_goals subst ty; subst value; simp [Ty.accepts]
  | binary op sign lhs rhs =>
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨left, hleft, hrest⟩ := bind_success _ _ _ he
    obtain ⟨right, hright, hvalue⟩ := bind_success _ _ _ hrest
    cases hop : compares op with
    | true =>
      have same : ty = .bool := by
        cases op <;> simp_all [compares, Certificate.expressionType, pure, Except.pure]
      subst ty
      exact binary_boolean op sign left right value hop hvalue
    | false =>
      cases htype : Certificate.expressionType ctx lhs with
      | error e => cases op <;> simp_all [compares, Certificate.expressionType, htype, bind, Except.bind]
      | ok leftType =>
        cases leftType with
        | bool | lane128 => cases op <;> simp_all [compares, Certificate.expressionType, htype, bind, Except.bind]
        | int w sourceSign kind =>
          obtain ⟨bits,rfl⟩ := accepts_integer w sourceSign kind left (type_correct p candidate image h a ir s ctx hc hd lhs _ _ htype hleft)
          have same : ty = .int w sign := by
            cases op <;> simp_all [compares, Certificate.expressionType, htype, bind, Except.bind, pure, Except.pure]
          subst ty
          exact binary_integer op sign w bits right value hop hvalue
  | andThen lhs rhs =>
    have same : ty = .bool := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨left, hleft, hrest⟩ := bind_success _ _ _ he
    obtain ⟨b, hb, hrest⟩ := bind_success _ _ _ hrest
    cases b
    · cases hrest; rfl
    · obtain ⟨right, hright, hrest⟩ := bind_success _ _ _ hrest
      obtain ⟨b, hb, hresult⟩ := bind_success _ _ _ hrest
      cases hresult; rfl
  | orElse lhs rhs =>
    have same : ty = .bool := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨left, hleft, hrest⟩ := bind_success _ _ _ he
    obtain ⟨b, hb, hrest⟩ := bind_success _ _ _ hrest
    cases b
    · obtain ⟨right, hright, hrest⟩ := bind_success _ _ _ hrest
      obtain ⟨b, hb, hresult⟩ := bind_success _ _ _ hrest
      cases hresult; rfl
    · cases hrest; rfl
  | boolNot arg =>
    have same : ty = .bool := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨argValue, harg, hrest⟩ := bind_success _ _ _ he
    obtain ⟨b, hb, hresult⟩ := bind_success _ _ _ hrest
    cases hresult; rfl
  | cast w sign arg =>
    have same : ty = .int w sign := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨argValue, harg, hrest⟩ := bind_success _ _ _ he
    obtain ⟨integer, hv, hresult⟩ := bind_success _ _ _ hrest
    cases hresult
    simp [Ty.accepts]
  | inRange sign arg lo hi =>
    have same : ty = .bool := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨argValue, harg, hrest⟩ := bind_success _ _ _ he
    obtain ⟨integer, hv, hresult⟩ := bind_success _ _ _ hrest
    cases hresult; rfl
  | safe op sign lhs rhs lo hi =>
    have same : ty = .bool := (Except.ok.inj ht).symm
    subst ty
    simp only [Showcase.FragmentV1.eval] at he
    obtain ⟨left, hl, hrest⟩ := bind_success _ _ _ he
    obtain ⟨right, hr, hrest⟩ := bind_success _ _ _ hrest
    obtain ⟨b, hb, hresult⟩ := bind_success _ _ _ hrest
    cases hresult; rfl
  | lane op args => cases ht

termination_by structural expr

#print axioms type_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
