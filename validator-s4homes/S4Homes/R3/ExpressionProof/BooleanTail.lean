import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BinaryPure

/-!
[observed] Adapted from `Simulation/Expressions/BooleanTail.lean`; S3 remains unchanged.
[inferred] Boolean equality uses the generator's one-bit signed extension,
not an integer-width approximation. Canonical 0/1 inputs make both signs injective.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — Boolean comparisons preserve source truth values.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe Expression
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def boolSignedCode (sign : Signedness) (r : Fin 31) : List Arm64.Instr :=
  if sign == .signed then [.bitfield .x64 true (reg r) (reg r) 0 0] else []

def boolExtended (sign : Signedness) (b : Bool) : Addr :=
  if sign == .signed then if b then -1 else 0 else valueBits (.bool b)

def booleanCode (sign : Signedness) (equal : Bool) : List Arm64.Instr :=
  boolSignedCode sign 0 ++ boolSignedCode sign 1 ++
    [comparison 0 1,conditionCode 0 ((if equal then CompareOp.eq else .ne).condition sign)]

private theorem bool_signed_recipe (sign : Signedness) (r : Fin 31) :
    ActionCode (signedExtend (reg r) .bool sign) (boolSignedCode sign r) := by
  intro initial
  cases sign <;> rfl

private theorem bool_signed_pure (sign : Signedness) (r : Fin 31) (hr : r = 0 ∨ r = 1) :
    PureCode (boolSignedCode sign r) where
  linear := by cases sign <;> rfl
  mem s := by cases sign <;> simp [boolSignedCode,Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,write_reg_mem]
  sp s := by cases sign <;> simp [boolSignedCode,Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,write_reg_sp]
  v s := by cases sign <;> simp [boolSignedCode,Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX]
  other s q h0 h1 := by
    have hqr : q ≠ r := by rcases hr with rfl | rfl <;> assumption
    cases sign <;> simp [boolSignedCode,Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,write_reg_other,hqr]
  access i hi state := by
    cases sign <;> simp only [boolSignedCode] at hi
    · cases hi
    · have he : i = .bitfield .x64 true (reg r) (reg r) 0 0 := List.mem_singleton.mp hi
      subst i
      rfl

private theorem bool_signed_value (sign : Signedness) (r : Fin 31) (b : Bool) (s : Arm64.State)
    (h : s.x r = valueBits (.bool b)) :
    (Lower.execList (boolSignedCode sign r) s).x r = boolExtended sign b := by
  have hm : Arm64.decodeBitMasks .x64 true 0 0 false = some (1,1) := by decide
  cases sign <;> cases b <;>
    simp [boolSignedCode,boolExtended,Arm64.execBitfield,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,hm,h,valueBits]

private theorem bool_signed_other (sign : Signedness) (r q : Fin 31) (h : q ≠ r) (s : Arm64.State) :
    (Lower.execList (boolSignedCode sign r) s).x q = s.x q := by
  cases sign <;> simp [boolSignedCode,Arm64.execBitfield,Arm64.State.write,Arm64.Width.bits,write_reg_other,h]

theorem boolean_recipe (sign : Signedness) (equal : Bool) :
    ActionCode (binaryAction .bool (if equal then .eq else .ne) sign) (booleanCode sign equal) := by
  have hc := action_sequence _ _ _ _ (bool_signed_recipe sign 0)
    (action_sequence _ _ _ _ (bool_signed_recipe sign 1)
      (action_sequence _ _ _ _ (action_instruction (comparison 0 1))
        (action_instruction (conditionCode 0 ((if equal then CompareOp.eq else .ne).condition sign)))))
  have he : binaryAction .bool (if equal then .eq else .ne) sign = (do
      signedExtend (reg 0) .bool sign
      signedExtend (reg 1) .bool sign
      ins (comparison 0 1)
      ins (conditionCode 0 ((if equal then CompareOp.eq else .ne).condition sign))) := by
    cases equal <;> cases sign <;> rfl
  rw [he]
  simpa only [booleanCode,List.append_assoc,List.cons_append,List.nil_append] using hc

theorem boolean_pure (sign : Signedness) (equal : Bool) : PureCode (booleanCode sign equal) := by
  have hh := (bool_signed_pure sign 0 (Or.inl rfl)).append
    ((bool_signed_pure sign 1 (Or.inr rfl)).append
      (PureCode.compare.append (PureCode.condition ((if equal then CompareOp.eq else .ne).condition sign))))
  simpa only [booleanCode,List.append_assoc,List.cons_append,List.nil_append] using hh

theorem boolean_value (sign : Signedness) (equal left right : Bool) (s : Arm64.State)
    (hl : s.x 0 = valueBits (.bool left)) (hr : s.x 1 = valueBits (.bool right)) :
    (Lower.execList (booleanCode sign equal) s).x 0 =
      valueBits (.bool (if equal then left == right else left != right)) := by
  let middle := Lower.execList (boolSignedCode sign 1) (Lower.execList (boolSignedCode sign 0) s)
  have hleft : middle.x 0 = boolExtended sign left :=
    (bool_signed_other sign 1 0 (by decide) _).trans (bool_signed_value sign 0 left s hl)
  have hright : middle.x 1 = boolExtended sign right :=
    bool_signed_value sign 1 right _ ((bool_signed_other sign 0 1 (by decide) s).trans hr)
  have hc := comparisonCode_value middle .w64 sign (if equal then .eq else .ne)
    (boolExtended sign left) (boolExtended sign right) hleft hright
  simp only [comparisonCode,signedCode,Width.bits,show ¬ (64 < 64) by decide,decide_false,
    Bool.and_false,Bool.false_eq_true,ite_false,List.nil_append] at hc
  have hvalue : CompareOp.value (if equal then .eq else .ne) sign (boolExtended sign left) (boolExtended sign right) =
      (if equal then left == right else left != right) := by
    cases sign <;> cases equal <;> cases left <;> cases right <;> decide
  rw [hvalue] at hc
  simpa only [booleanCode,Lower.execList_append] using hc

#print axioms boolean_recipe
#print axioms boolean_value
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
