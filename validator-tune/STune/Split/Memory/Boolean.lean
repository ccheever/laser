import STune.Symbolic

/-!
[inferred] A local Boolean canonicalizer makes the XOR-one representation of
an inverted CSET agree with the corresponding inverted NZCV condition.
-- @ref LLP 0002.003#34-producers — justify Boolean recipe equalities in the actual scalar semantics.
-/
namespace STune.Split.Memory.Boolean
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem condition_flip (bits condition : BitVec 4) (bound : condition.toNat < 14) :
    Arm64.condition (flagsOfBits bits) (condition ^^^ 1) = !Arm64.condition (flagsOfBits bits) condition := by
  have all : ∀ bits : BitVec 4, ∀ condition : BitVec 4, condition.toNat < 14 →
      Arm64.condition (flagsOfBits bits) (condition ^^^ 1) = !Arm64.condition (flagsOfBits bits) condition := by decide +kernel
  exact all bits condition bound

def canonical : Term → Term
  | .apply (.logic .x64 .eor false false)
      (.apply (.select .x64 .csinc condition) (.literal 0) (.literal 0) _ flags) (.literal 1) _ _ =>
    if condition.toNat < 14 then
      .apply (.select .x64 .csinc (condition ^^^ 1)) zero zero zero flags
    else .apply (.logic .x64 .eor false false)
      (.apply (.select .x64 .csinc condition) zero zero zero flags) (.literal 1) zero zero
  | term => term

theorem canonical_eval (term : Term) (environment : Variable → Addr) :
    (canonical term).eval environment = term.eval environment := by
  unfold canonical
  split
  · rename_i original condition unused flags more last
    split
    · rename_i bound
      simp only [Term.eval,zero,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq,
        Bool.false_eq_true,↓reduceIte,
        condition_flip _ condition bound]
      cases selected : Arm64.condition (flagsOfBits ((flags.eval environment).setWidth 4)) condition <;> rfl
    · simp only [Term.eval,zero,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq,
        Bool.false_eq_true,↓reduceIte]
      rfl
  · rfl

#print axioms condition_flip
#print axioms canonical_eval
end STune.Split.Memory.Boolean
