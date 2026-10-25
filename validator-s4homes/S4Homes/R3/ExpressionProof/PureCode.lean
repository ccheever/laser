import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Pure
import Validator.Lower.FragmentV1.ScalarIR

/-!
[observed] Adapted from `Simulation/Expressions/PureCode.lean`; S3 remains unchanged.
[inferred] Architectural frame proofs for the scalar suffix ingredients.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — unary scalar and Boolean recipes touch scratch registers only.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

private theorem write_v (s : Arm64.State) (r : Fin 31) (value : Addr) :
    (s.writeX (reg r) value).v = s.v := by simp [Arm64.State.writeX, reg_toNat]

theorem PureCode.negate : PureCode [Recipe.negate 0] where
  linear := rfl
  mem s := by simp only [Lower.execList_cons, Lower.execList_nil, negate_correct, write_reg_mem]
  sp s := by simp only [Lower.execList_cons, Lower.execList_nil, negate_correct, write_reg_sp]
  v s := by simp only [Lower.execList_cons, Lower.execList_nil, negate_correct, write_v]
  other s r h0 _ := by rw [Lower.execList_cons, Lower.execList_nil, negate_correct, write_reg_other s 0 r _ h0]
  access i hi state := by have he := List.mem_singleton.mp hi; subst i; rfl

theorem PureCode.complement : PureCode [Recipe.complement 0] where
  linear := rfl
  mem s := by simp only [Lower.execList_cons, Lower.execList_nil, complement_correct, write_reg_mem]
  sp s := by simp only [Lower.execList_cons, Lower.execList_nil, complement_correct, write_reg_sp]
  v s := by simp only [Lower.execList_cons, Lower.execList_nil, complement_correct, write_v]
  other s r h0 _ := by rw [Lower.execList_cons, Lower.execList_nil, complement_correct, write_reg_other s 0 r _ h0]
  access i hi state := by have he := List.mem_singleton.mp hi; subst i; rfl

theorem PureCode.normalize (width : Width) : PureCode (normalizeCode width 0) where
  linear := normalizeCode_linear _ _
  mem s := Expression.normalize_mem s width
  sp s := by
    unfold normalizeCode
    split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, write_reg_sp]
  v s := by
    unfold normalizeCode
    split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, write_v]
  other s r h0 _ := Expression.normalize_other s width r h0
  access i hi state := by
    unfold normalizeCode at hi
    split at hi
    · have he := List.mem_singleton.mp hi; subst i; rfl
    · cases hi

theorem PureCode.signed (width : Width) (sign : Signedness) : PureCode (signedCode width sign 0) where
  linear := signedCode_linear _ _ _
  mem s := signedCode_mem s width sign 0
  sp s := by
    unfold signedCode
    split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, write_reg_sp]
  v s := by
    unfold signedCode
    split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, write_v]
  other s r h0 _ := signedCode_other s width sign 0 r h0
  access i hi state := by
    unfold signedCode at hi
    split at hi
    · have he := List.mem_singleton.mp hi; subst i; rfl
    · cases hi

theorem PureCode.cast (source target : Width) (sign : Signedness) :
    PureCode (castCode source target sign) := (PureCode.signed source sign).append (PureCode.normalize target)

theorem PureCode.count (trailing : Bool) : PureCode (countCode trailing 0) where
  linear := by cases trailing <;> rfl
  mem s := by cases trailing <;> simp [countCode, Arm64.execBit, Arm64.State.write, Arm64.Width.bits, write_reg_mem]
  sp s := by cases trailing <;> simp [countCode, Arm64.execBit, Arm64.State.write, Arm64.Width.bits, write_reg_sp]
  v s := by cases trailing <;> simp [countCode, Arm64.execBit, Arm64.State.write, Arm64.Width.bits, write_v]
  other s r h0 _ := by
    cases trailing <;> simp [countCode, Arm64.execBit, Arm64.State.write, Arm64.Width.bits, write_reg_other, h0]
  access i hi state := by
    cases trailing <;> simp [countCode] at hi
    · subst i; rfl
    · rcases hi with rfl | rfl <;> rfl

theorem PureCode.unaryCount (width : Width) (sign : Signedness) (trailing : Bool) :
    PureCode (unaryCountCode width sign trailing) :=
  (PureCode.signed width sign).append (PureCode.count trailing)

theorem PureCode.boolNot : PureCode boolNotCode := by
  apply (PureCode.constant 1 (Or.inr rfl) 1).append
  refine ⟨rfl, ?_, ?_, ?_, ?_, ?_⟩
  · intro s; simp [logical_correct, show Arm64.Logic.eor ≠ .ands by decide]
  · intro s; simp [logical_correct, show Arm64.Logic.eor ≠ .ands by decide, write_reg_sp]
  · intro s; simp [logical_correct, show Arm64.Logic.eor ≠ .ands by decide, write_v]
  · intro s r h0 _
    rw [Lower.execList_cons, Lower.execList_nil, logical_correct _ _ _ _ _ (by decide), write_reg_other s 0 r _ h0]
  · intro i hi state; have he := List.mem_singleton.mp hi; subst i; rfl

#print axioms PureCode.unaryCount
#print axioms PureCode.boolNot
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
