import Validator.Showcase.LexerCore.Rules.Arithmetic

/-!
[inferred] Interpret a bounded size as its mathematical unsigned integer.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar range and narrowing checks.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules
 theorem size_as_int (n : Nat) (bound : n < 2^64) :
    Value.asInt .unsigned (.bits .w64 (BitVec.ofNat 64 n)) = .ok (Int.ofNat n) := by
  simp [Value.asInt,integer,Width.bits,BEq.beq,instBEqSignedness.beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,Signedness.ctorIdx,Pure.pure,Except.pure]
end Validator.Showcase.FragmentV1.Hoare.CoreRules
