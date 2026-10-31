import SDscan.Split.InlineIdent.ScalarHelper.Code
import SDscan.Split.InlineIdent.Scan
import SShape.Split.Values.MacroTarget

/-! [inferred] Scalar classifier equations for the actual inline predecessor.
-- @ref LLP 0002.003#34-producers — connect the frozen scalar predicate to the same byte rule.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarWordCode : List Arm64.Instr := (sourceCode.toList.drop 5).take 11

theorem scalar_word_code : scalarWordCode = SShape.Split.Values.MacroTarget.word 12 0 := by
  decide +kernel

theorem scalar_word_value (s : Arm64.State) :
    (Lower.execList scalarWordCode s).x 0 =
      if SShape.Split.Values.wordPredicate (s.x 12) then 1 else 0 := by
  rw [scalar_word_code]
  rw [SShape.Split.Values.MacroTarget.word_value s 12 0 (by decide) (by decide) (by decide),
    ←SShape.Split.Values.word_fold]

theorem scalar_word_byte : ∀ byte : Byte,
    SShape.Split.Values.wordPredicate (byte.setWidth 64) =
      (Spec.letter byte || (48 ≤ byte && byte ≤ 57) || byte == 95) := by decide +kernel

theorem scalar_letter_byte : ∀ byte : Byte,
    (((65 : Addr).ule (byte.setWidth 64) && (byte.setWidth 64).ule 90) ||
      ((97 : Addr).ule (byte.setWidth 64) && (byte.setWidth 64).ule 122)) = Spec.letter byte := by decide +kernel

theorem scalar_continues (byte next : Byte) :
    Spec.continues byte next =
      (SShape.Split.Values.wordPredicate (byte.setWidth 64) || (byte == 45 && Spec.letter next)) := by
  rw [scalar_word_byte]
  rfl

#print axioms scalar_word_value
#print axioms scalar_continues
end SDscan.Split.InlineIdent.ScalarHelper
