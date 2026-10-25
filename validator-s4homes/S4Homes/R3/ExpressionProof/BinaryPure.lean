import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BinaryTail

/-!
[observed] Adapted from `Simulation/Expressions/BinaryPure.lean`; S3 remains unchanged.
[inferred] Binary integer suffixes preserve all source storage and non-scratch
registers; comparisons may change only flags and x0/x1.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar binary suffix framing.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 Recipe Expression
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

private theorem write_v (s : Arm64.State) (r : Fin 31) (value : Addr) : (s.writeX (reg r) value).v = s.v := by
  simp [Arm64.State.writeX,reg_toNat]

theorem PureCode.arithmetic (op : Op) : PureCode [op.instruction] where
  linear := by cases op <;> rfl
  mem s := by simp only [Lower.execList_cons,Lower.execList_nil,Op.correct,write_reg_mem]
  sp s := by simp only [Lower.execList_cons,Lower.execList_nil,Op.correct,write_reg_sp]
  v s := by simp only [Lower.execList_cons,Lower.execList_nil,Op.correct,write_v]
  other s r h0 _ := by rw [Lower.execList_cons,Lower.execList_nil,Op.correct,write_reg_other s 0 r _ h0]
  access i hi state := by have he := List.mem_singleton.mp hi; subst i; cases op <;> rfl

theorem PureCode.signedAt (width : Width) (sign : Signedness) (r : Fin 31) (hr : r = 0 ∨ r = 1) :
    PureCode (signedCode width sign r) where
  linear := signedCode_linear _ _ _
  mem s := signedCode_mem _ _ _ _
  sp s := by
    unfold signedCode
    split <;> simp [Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,write_reg_sp]
  v s := by
    unfold signedCode
    split <;> simp [Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,write_v]
  other s q h0 h1 := signedCode_other _ _ _ _ _ (by rcases hr with rfl | rfl <;> assumption)
  access i hi state := by
    unfold signedCode at hi
    split at hi
    · have he := List.mem_singleton.mp hi; subst i; rfl
    · cases hi

theorem PureCode.compare : PureCode [comparison 0 1] where
  linear := rfl
  mem s := by simp only [Lower.execList_cons,Lower.execList_nil,comparison_correct]
  sp s := by simp only [Lower.execList_cons,Lower.execList_nil,comparison_correct]
  v s := by simp only [Lower.execList_cons,Lower.execList_nil,comparison_correct]
  other s r _ _ := by simp only [Lower.execList_cons,Lower.execList_nil,comparison_correct]
  access i hi state := by have he := List.mem_singleton.mp hi; subst i; rfl

theorem PureCode.condition (cond : Fin 14) : PureCode [conditionCode 0 cond] where
  linear := rfl
  mem s := by simp only [Lower.execList_cons,Lower.execList_nil,conditionCode_mem]
  sp s := by simp [conditionCode,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,write_reg_sp]
  v s := by simp [conditionCode,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,write_v]
  other s r h0 _ := by simp only [Lower.execList_cons,Lower.execList_nil,conditionCode_other _ _ _ _ h0]
  access i hi state := by have he := List.mem_singleton.mp hi; subst i; rfl

theorem PureCode.variableShift (op : Arm64.Shift) : PureCode [variableShift op 0 0 1] where
  linear := rfl
  mem s := by simp [Recipe.variableShift,Arm64.State.write,Arm64.Width.bits,write_reg_mem]
  sp s := by simp [Recipe.variableShift,Arm64.State.write,Arm64.Width.bits,write_reg_sp]
  v s := by simp [Recipe.variableShift,Arm64.State.write,Arm64.Width.bits,write_v]
  other s r h0 _ := by simp [Recipe.variableShift,Arm64.State.write,Arm64.Width.bits,write_reg_other,h0]
  access i hi state := by have he := List.mem_singleton.mp hi; subst i; rfl

private theorem PureCode.comparison (width : Width) (sign : Signedness) (op : CompareOp) :
    PureCode (comparisonCode width sign op) := by
  have hh := (PureCode.signedAt width sign 0 (Or.inl rfl)).append
    ((PureCode.signedAt width sign 1 (Or.inr rfl)).append
      (PureCode.compare.append (PureCode.condition (op.condition sign))))
  simpa only [comparisonCode,List.append_assoc,List.cons_append,List.nil_append] using hh

theorem integer_pure (width : Width) (op : BinOp) (sign : Signedness) : PureCode (integerCode width op sign) := by
  cases op with
  | add => exact (PureCode.arithmetic .add).append (PureCode.normalize width)
  | sub => exact (PureCode.arithmetic .sub).append (PureCode.normalize width)
  | mul => exact (PureCode.arithmetic .mul).append (PureCode.normalize width)
  | and => exact (PureCode.arithmetic .and).append (PureCode.normalize width)
  | or => exact (PureCode.arithmetic .or).append (PureCode.normalize width)
  | xor => exact (PureCode.arithmetic .xor).append (PureCode.normalize width)
  | shl =>
    exact (PureCode.variableShift .lsl).append (PureCode.normalize width)
  | shr =>
    exact ((PureCode.signed width sign).append
      (PureCode.variableShift (if sign == .signed then .asr else .lsr))).append (PureCode.normalize width)
  | eq => exact PureCode.comparison width sign .eq
  | ne => exact PureCode.comparison width sign .ne
  | lt => exact PureCode.comparison width sign .lt
  | le => exact PureCode.comparison width sign .le
  | gt => exact PureCode.comparison width sign .gt
  | ge => exact PureCode.comparison width sign .ge
  | div | rem => exact PureCode.nil

#print axioms integer_pure
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
