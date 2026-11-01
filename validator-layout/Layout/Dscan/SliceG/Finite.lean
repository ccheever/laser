import Layout.Dscan.Checker

/-! [inferred] Small finite certificates compose without evaluating them again.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG.Finite
set_option autoImplicit false
set_option Elab.async false

def Range (p : Nat → Bool) (start count : Nat) : Prop :=
  (List.range' start count).all p = true

instance (p : Nat → Bool) (start count : Nat) : Decidable (Range p start count) := by
  unfold Range
  infer_instance

theorem nil (p : Nat → Bool) (start : Nat) : Range p start 0 := rfl

theorem cons {p : Nat → Bool} {start count : Nat}
    (head : p start = true) (tail : Range p (start+1) count) :
    Range p start (count+1) := by
  change (p start && (List.range' (start+1) count).all p) = true
  exact Bool.and_eq_true_iff.mpr ⟨head,tail⟩

theorem append {p : Nat → Bool} {start left right : Nat}
    (first : Range p start left) (rest : Range p (start+left) right) :
    Range p start (left+right) := by
  unfold Range at *
  rw [← List.range'_append_1,List.all_append]
  exact Bool.and_eq_true_iff.mpr ⟨first,rest⟩

theorem cell {p : Nat → Bool} {start count : Nat} (checked : Range p start count)
    (index : Nat) (lo : start ≤ index) (hi : index < start+count) : p index = true :=
  List.all_eq_true.mp checked index (List.mem_range'_1.mpr ⟨lo,hi⟩)

end Layout.Dscan.SliceG.Finite
