import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.PureCode
import S4Homes.R3.ExpressionProof.Shape

/-!
[observed] Adapted from `Simulation/Expressions/Unary.lean`; S3 remains unchanged.
[inferred] Unary scalar evaluation composes a recursively simulated child
with the exact recipe suffix, including the source's 64-bit count semantics.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve negation, complement and both bit counts.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def unaryAction (ty : Ty) (op : UnOp) (sign : Signedness) : Build Unit :=
  match op with
  | .neg => do ins (negate 0); FragmentV1Alloc.normalize 0 ty
  | .not => do ins (complement 0); FragmentV1Alloc.normalize 0 ty
  | .clz | .ctz => do
    signedExtend 0 ty sign
    if op == .ctz then ins (.bit .x64 .rbit 0 0)
    ins (.bit .x64 .clz 0 0)

def unaryCode (width : Width) (op : UnOp) (sign : Signedness) : List Arm64.Instr :=
  match op with
  | .neg => [negate 0] ++ normalizeCode width 0
  | .not => [complement 0] ++ normalizeCode width 0
  | .clz => unaryCountCode width sign false
  | .ctz => unaryCountCode width sign true

theorem unaryCode_pure (width : Width) (op : UnOp) (sign : Signedness) : PureCode (unaryCode width op sign) := by
  cases op
  · exact PureCode.negate.append (PureCode.normalize width)
  · exact PureCode.complement.append (PureCode.normalize width)
  · exact PureCode.unaryCount width sign true
  · exact PureCode.unaryCount width sign false

theorem unary_recipe (w : Width) (sourceSign sign : Signedness) (kind : SourceKind) (op : UnOp) :
    ActionCode (unaryAction (.int w sourceSign kind) op sign) (unaryCode w op sign) := by
  cases op with
  | neg => exact action_sequence _ _ _ _ (action_instruction _) (action_normalize w 0 sourceSign kind)
  | not => exact action_sequence _ _ _ _ (action_instruction _) (action_normalize w 0 sourceSign kind)
  | ctz =>
    exact action_sequence _ _ _ _ (action_signed w 0 sign sourceSign kind)
      (action_sequence _ _ _ _ (action_instruction _) (action_instruction _))
  | clz =>
    change ActionCode (do
      signedExtend 0 (.int w sourceSign kind) sign
      ins (.bit .x64 .clz 0 0)) (signedCode w sign 0 ++ [.bit .x64 .clz 0 0])
    exact action_sequence _ _ _ _ (action_signed w 0 sign sourceSign kind) (action_instruction _)

theorem unary_value (w : Width) (bits : BitVec w.bits) (op : UnOp) (sign : Signedness)
    (s : Arm64.State) (value : Value) (h : s.x 0 = valueBits (.bits w bits))
    (hv : evalUnary op sign (.bits w bits) = .ok value) :
    (Lower.execList (unaryCode w op sign) s).x 0 = valueBits value := by
  cases op with
  | neg =>
    have he : value = .bits w (-bits) := (Except.ok.inj hv).symm
    subst value
    simp only [unaryCode, Lower.execList_append, normalizeCode_value, Lower.execList_cons,
      Lower.execList_nil, negate_correct, write_reg_same, h, valueBits, Expression.trunc_neg,
      BitVec.setWidth_setWidth_of_le _ (width_le64 w), BitVec.setWidth_eq]
  | not =>
    have he : value = .bits w (~~~bits) := (Except.ok.inj hv).symm
    subst value
    simp only [unaryCode, Lower.execList_append, normalizeCode_value, Lower.execList_cons,
      Lower.execList_nil, complement_correct, write_reg_same, h, valueBits,
      BitVec.setWidth_not (width_le64 w), BitVec.setWidth_setWidth_of_le _ (width_le64 w), BitVec.setWidth_eq]
  | ctz =>
    have he := Except.ok.inj hv
    rw [← he]
    exact unaryCountCode_value s w sign true bits h
  | clz =>
    have he := Except.ok.inj hv
    rw [← he]
    exact unaryCountCode_value s w sign false bits h

/-- The recursive premise is only the child's expression result, never a
statement or a whole-callee execution premise. -/
theorem unary_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (op : UnOp) (sign : Signedness) (arg : Expr) (value : Value)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hs : Slice image ctx depth (.unary op sign arg) start finish)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.unary op sign arg) = .ok value)
    (ih : ∀ middle argValue, Showcase.FragmentV1.eval ir.frame ir.state arg = .ok argValue →
      Slice image ctx (depth+1) arg start middle →
      Result p image a ir s ctx (depth+1) middle argValue) :
    Result p image a ir s ctx depth finish value := by
  have hdepth := depth_bound image ctx depth (.unary op sign arg) start finish hs
  have hexpr : ExpressionProof.expression ctx depth (.unary op sign arg) =
      (do ExpressionProof.expression ctx (depth+1) arg; let ty ← Certificate.expressionType ctx arg; unaryAction ty op sign) := by
    cases op <;> rw [ExpressionProof.expression] <;> simp only [show ¬ depth ≥ 64 by omega, ite_false] <;> rfl
  obtain ⟨ty, hty⟩ : ∃ ty, Certificate.expressionType ctx arg = .ok ty := by
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    rw [hexpr] at hb
    exact builder_type _ _ _ _ _ hb
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue, harg, hvalue⟩ := bind_success _ _ _ heval
  cases argValue with
  | bool b | lane128 b => cases hvalue
  | bits w bits =>
    have hshape := type_correct p candidate image h a ir s ctx hc hd arg ty (.bits w bits) hty harg
    cases ty with
    | bool | lane128 => simp [Ty.accepts] at hshape
    | int sourceWidth sourceSign kind =>
      have same : sourceWidth = w := by simpa [Ty.accepts, width_beq] using hshape
      subst sourceWidth
      apply extend_pure p candidate image h a ir s ctx depth start finish (.unary op sign arg) arg
        (unaryAction (.int w sourceSign kind) op sign) (unaryCode w op sign) (.bits w bits) value
      · rw [hexpr, hty]; rfl
      · exact unary_recipe w sourceSign sign kind op
      · exact unaryCode_pure w op sign
      · exact hs
      · intro middle hslice; exact ih middle _ harg hslice
      · intro t ht; exact unary_value w bits op sign t value ht hvalue

#print axioms unary_correct
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
