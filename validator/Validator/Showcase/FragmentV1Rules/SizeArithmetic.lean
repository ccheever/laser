import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!
[inferred] Preserve small arithmetic certificates when expressions nest range checks.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked size arithmetic without whole-expression normalization.
-/
namespace Validator.Showcase.FragmentV1.Hoare
set_option backward.isDefEq.respectTransparency false

theorem size_add_one (n : Nat) :
    evalBinary .add .unsigned (.bits .w64 (BitVec.ofNat 64 n)) (.bits .w64 1) =
      .ok (.bits .w64 (BitVec.ofNat 64 (n+1))) := by
  rw [unsigned_add]
  exact congrArg (fun v => Except.ok (Value.bits .w64 v)) (BitVec.ofNat_add n 1).symm

theorem size_safe_add_one (n : Nat) (bound : n+1 ≤ 9007199254740991) :
    safeResult .add .unsigned (.bits .w64 (BitVec.ofNat 64 n)) (.bits .w64 1) 0 9007199254740991 = .ok true :=
  safe_size_add n 1 bound

theorem size_sub_eval (x y : Nat) (bound : x < 2^64) (le : y ≤ x) :
    evalBinary .sub .unsigned (.bits .w64 (BitVec.ofNat 64 x)) (.bits .w64 (BitVec.ofNat 64 y)) =
      .ok (.bits .w64 (BitVec.ofNat 64 (x-y))) := by
  rw [unsigned_sub,ofNat64_sub x y bound le]

theorem eval_bool_of_ok {x : EvalM Bool} {b : Bool} (h : x = .ok b) :
    (do pure (Value.bool (← x))) = .ok (Value.bool b) := by rw [h]; rfl

theorem size_le_true (x y : Nat) (hx : x < 2^64) (hy : y < 2^64) (h : x ≤ y) :
    evalBinary .le .unsigned (.bits .w64 (BitVec.ofNat 64 x)) (.bits .w64 (BitVec.ofNat 64 y)) = .ok (.bool true) := by
  simp only [unsigned_le,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy,decide_eq_true h]

#print axioms size_add_one
end Validator.Showcase.FragmentV1.Hoare
