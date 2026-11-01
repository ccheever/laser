import Layout.Dscan.SliceG.FastCheck
import Layout.Dscan.SliceG.Finite

/-! [inferred] Logical assembly of separately kernel-checked finite cells.
No large conjunction is recomputed to combine the certificates.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

def checkedRange (start count : Nat) : Prop :=
  (List.range' start count).all (fun i => accepted blocks[i]!) = true

theorem range_nil (start : Nat) : checkedRange start 0 := rfl

theorem range_cons {start count : Nat}
    (head : accepted blocks[start]! = true) (tail : checkedRange (start+1) count) :
    checkedRange start (count+1) := by
  change (accepted blocks[start]! &&
    (List.range' (start+1) count).all (fun i => accepted blocks[i]!)) = true
  exact Bool.and_eq_true_iff.mpr ⟨head,tail⟩

theorem range_append {start left right : Nat}
    (first : checkedRange start left) (rest : checkedRange (start+left) right) :
    checkedRange start (left+right) := by
  unfold checkedRange at *
  rw [← List.range'_append_1,List.all_append]
  exact Bool.and_eq_true_iff.mpr ⟨first,rest⟩

theorem blocks_of_range (checked : checkedRange 0 940) :
    blocks.all accepted = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have small : index < 940 := bound
  have member : index ∈ List.range' 0 940 := by
    simp only [List.mem_range'_1,Nat.zero_add]
    exact ⟨Nat.zero_le _,small⟩
  have cell := List.all_eq_true.mp checked index member
  simpa only [getElem!_pos blocks index bound] using cell

end Layout.Dscan.SliceG
