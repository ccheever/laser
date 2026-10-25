import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.PureCode
import S4Homes.R3.ExpressionProof.Shape

/-!
[observed] Adapted from `Simulation/Expressions/BinaryTail.lean`; S3 remains unchanged.
[inferred] The integer binary suffix uses the already proved arithmetic,
comparison and bounded-shift recipes. Both operands have been restored to
x0/x1 before this suffix runs.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reuse scalar integer operator semantics in generic expressions.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe Expression
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) : Build Unit :=
  match op with
  | .add | .sub => do
    ins (.addSub .x64 (op == .sub) false 0 0 (.shifted 1 .lsl 0))
    FragmentV1Alloc.normalize 0 ty
  | .mul => do ins (.multiply .x64 false 0 0 1 31); FragmentV1Alloc.normalize 0 ty
  | .and | .or | .xor => do
    ins (.logical .x64 (if op == .and then .and else if op == .or then .orr else .eor)
      false 0 0 (.shifted 1 .lsl 0))
    FragmentV1Alloc.normalize 0 ty
  | .shl | .shr => do
    if op == .shr then signedExtend 0 ty sign
    ins (.shiftVar .x64 (if op == .shl then .lsl else if sign == .signed then .asr else .lsr) 0 0 1)
    FragmentV1Alloc.normalize 0 ty
  | .eq | .ne | .lt | .le | .gt | .ge => do
    signedExtend 0 ty sign
    signedExtend 1 ty sign
    FragmentV1Alloc.compare 0 1
    setCondition 0 (comparisonCondition op sign)
  | .div | .rem => throw (.unsupported "integer division/remainder")

def integerCode (width : Width) (op : BinOp) (sign : Signedness) : List Arm64.Instr :=
  match op with
  | .add => [Op.instruction .add] ++ normalizeCode width 0
  | .sub => [Op.instruction .sub] ++ normalizeCode width 0
  | .mul => [Op.instruction .mul] ++ normalizeCode width 0
  | .and => [Op.instruction .and] ++ normalizeCode width 0
  | .or => [Op.instruction .or] ++ normalizeCode width 0
  | .xor => [Op.instruction .xor] ++ normalizeCode width 0
  | .shl => shiftCode width sign true
  | .shr => shiftCode width sign false
  | .eq => comparisonCode width sign .eq
  | .ne => comparisonCode width sign .ne
  | .lt => comparisonCode width sign .lt
  | .le => comparisonCode width sign .le
  | .gt => comparisonCode width sign .gt
  | .ge => comparisonCode width sign .ge
  | .div | .rem => []

private theorem comparison_recipe (width : Width) (sourceSign sign : Signedness) (kind : SourceKind) (cmp : CompareOp) :
    ActionCode (binaryAction (.int width sourceSign kind) cmp.ir sign) (comparisonCode width sign cmp) := by
  have hc := action_sequence _ _ _ _ (action_signed width 0 sign sourceSign kind)
    (action_sequence _ _ _ _ (action_signed width 1 sign sourceSign kind)
      (action_sequence _ _ _ _ (action_instruction (comparison 0 1))
        (action_instruction (conditionCode 0 (cmp.condition sign)))))
  have he : binaryAction (.int width sourceSign kind) cmp.ir sign = (do
      signedExtend (reg 0) (.int width sourceSign kind) sign
      signedExtend (reg 1) (.int width sourceSign kind) sign
      ins (comparison 0 1)
      ins (conditionCode 0 (cmp.condition sign))) := by
    cases cmp <;> cases sign <;> rfl
  rw [he]
  simpa only [comparisonCode,List.append_assoc,List.cons_append,List.nil_append] using hc

theorem integer_recipe (width : Width) (sourceSign sign : Signedness) (kind : SourceKind) (op : BinOp)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem) :
    ActionCode (binaryAction (.int width sourceSign kind) op sign) (integerCode width op sign) := by
  cases op with
  | div | rem => contradiction
  | add | sub | mul | and | or | xor =>
    all_goals exact action_sequence _ _ _ _ (action_instruction _) (action_normalize width 0 sourceSign kind)
  | shl =>
    change ActionCode (do ins (variableShift .lsl 0 0 1); FragmentV1Alloc.normalize 0 (.int width sourceSign kind))
      ([variableShift .lsl 0 0 1] ++ normalizeCode width 0)
    exact action_sequence _ _ _ _ (action_instruction _) (action_normalize width 0 sourceSign kind)
  | shr =>
    have hc := action_sequence _ _ _ _ (action_signed width 0 sign sourceSign kind)
      (action_sequence _ _ _ _
        (action_instruction (variableShift (if sign == .signed then .asr else .lsr) 0 0 1))
        (action_normalize width 0 sourceSign kind))
    simpa [binaryAction,integerCode,shiftCode,List.append_assoc,binop_beq,
      show reg 0 = (0 : Arm64.Reg) by rfl,show reg 1 = (1 : Arm64.Reg) by rfl,variableShift] using hc
  | eq => exact comparison_recipe width sourceSign sign kind .eq
  | ne => exact comparison_recipe width sourceSign sign kind .ne
  | lt => exact comparison_recipe width sourceSign sign kind .lt
  | le => exact comparison_recipe width sourceSign sign kind .le
  | gt => exact comparison_recipe width sourceSign sign kind .gt
  | ge => exact comparison_recipe width sourceSign sign kind .ge

private theorem arithmetic_value (width : Width) (op : Op) (s : Arm64.State)
    (a b : BitVec width.bits) (ha : s.x 0 = a.setWidth 64) (hb : s.x 1 = b.setWidth 64) :
    (Lower.execList ([op.instruction] ++ normalizeCode width 0) s).x 0 =
      valueBits (.bits width (op.bits a b)) := by
  rw [Lower.execList_append,normalizeCode_value]
  simp only [Lower.execList_cons,Lower.execList_nil,Op.correct,write_reg_same,ha,hb,valueBits]
  exact narrow_op width op a b

theorem integer_value (width : Width) (op : BinOp) (sign : Signedness) (s : Arm64.State)
    (a : BitVec width.bits) (right value : Value)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem)
    (ha : s.x 0 = valueBits (.bits width a)) (hb : s.x 1 = valueBits right)
    (h : evalBinary op sign (.bits width a) right = .ok value) :
    (Lower.execList (integerCode width op sign) s).x 0 = valueBits value := by
  cases right with
  | bool b | lane128 b => cases h
  | bits countWidth b =>
    by_cases hshift : op = .shl ∨ op = .shr
    · have hcount : b.toNat < width.bits := by
        by_cases he : b.toNat < width.bits
        · exact he
        · rcases hshift with rfl | rfl
          all_goals simp [evalBinary,binop_beq,show b.toNat ≥ width.bits by omega] at h
      rcases hshift with rfl | rfl
      · have hv := shift_evalBinary width countWidth sign true a b hcount
        have same := Except.ok.inj (hv.symm.trans h)
        rw [← same]
        exact shiftCode_value s width countWidth sign true a b ha hb hcount
      · have hv := shift_evalBinary width countWidth sign false a b hcount
        have same := Except.ok.inj (hv.symm.trans h)
        rw [← same]
        exact shiftCode_value s width countWidth sign false a b ha hb hcount
    · have hnshl : op ≠ .shl := fun he => hshift (Or.inl he)
      have hnshr : op ≠ .shr := fun he => hshift (Or.inr he)
      have sameWidth : width = countWidth := by
        by_cases he : width = countWidth
        · exact he
        · simp [evalBinary,binop_beq,hnshl,hnshr,he] at h
      subst countWidth
      cases op with
      | div | rem | shl | shr => contradiction
      | add =>
        have same : value = .bits width (a+b) := by simpa [evalBinary,binop_beq,pure,Except.pure] using h.symm
        subst value
        exact arithmetic_value width .add s a b ha hb
      | sub =>
        have same : value = .bits width (a-b) := by simpa [evalBinary,binop_beq,pure,Except.pure] using h.symm
        subst value
        exact arithmetic_value width .sub s a b ha hb
      | mul =>
        have same : value = .bits width (a*b) := by simpa [evalBinary,binop_beq,pure,Except.pure] using h.symm
        subst value
        exact arithmetic_value width .mul s a b ha hb
      | and =>
        have same : value = .bits width (a &&& b) := by simpa [evalBinary,binop_beq,pure,Except.pure] using h.symm
        subst value
        exact arithmetic_value width .and s a b ha hb
      | or =>
        have same : value = .bits width (a ||| b) := by simpa [evalBinary,binop_beq,pure,Except.pure] using h.symm
        subst value
        exact arithmetic_value width .or s a b ha hb
      | xor =>
        have same : value = .bits width (a ^^^ b) := by simpa [evalBinary,binop_beq,pure,Except.pure] using h.symm
        subst value
        exact arithmetic_value width .xor s a b ha hb
      | eq =>
        have same := Except.ok.inj ((comparison_evalBinary .eq width sign a b).symm.trans h)
        rw [← same]
        exact comparisonCode_value s width sign .eq a b ha hb
      | ne =>
        have same := Except.ok.inj ((comparison_evalBinary .ne width sign a b).symm.trans h)
        rw [← same]
        exact comparisonCode_value s width sign .ne a b ha hb
      | lt =>
        have same := Except.ok.inj ((comparison_evalBinary .lt width sign a b).symm.trans h)
        rw [← same]
        exact comparisonCode_value s width sign .lt a b ha hb
      | le =>
        have same := Except.ok.inj ((comparison_evalBinary .le width sign a b).symm.trans h)
        rw [← same]
        exact comparisonCode_value s width sign .le a b ha hb
      | gt =>
        have same := Except.ok.inj ((comparison_evalBinary .gt width sign a b).symm.trans h)
        rw [← same]
        exact comparisonCode_value s width sign .gt a b ha hb
      | ge =>
        have same := Except.ok.inj ((comparison_evalBinary .ge width sign a b).symm.trans h)
        rw [← same]
        exact comparisonCode_value s width sign .ge a b ha hb

#print axioms integer_recipe
#print axioms integer_value
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
