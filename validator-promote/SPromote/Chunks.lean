import Std

/-!
[inferred] Chunking is only a kernel-checking optimization. This generic lookup
law connects chunked literal instruction certificates to the complete list.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve exact complete-image lookup through bounded chunks.
-/
namespace SPromote.Chunks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def prefixSize (chunks : List (List α)) (index : Nat) : Nat :=
  ((chunks.take index).map List.length).sum

theorem flatten_lookup (chunks : List (List α)) (index offset : Nat) (part : List α)
    (found : chunks[index]? = some part) (bound : offset < part.length) :
    chunks.flatten[prefixSize chunks index+offset]? = part[offset]? := by
  induction chunks generalizing index with
  | nil => simp at found
  | cons head tail ih =>
    cases index with
    | zero =>
      have same : head = part := Option.some.inj found
      subst part
      simp only [prefixSize,List.take_zero,List.map_nil,List.sum_nil,Nat.zero_add,List.flatten_cons]
      exact List.getElem?_append_left bound
    | succ index =>
      have tailFound : tail[index]? = some part := found
      have result := ih index tailFound
      simp only [prefixSize,List.take_succ_cons,List.map_cons,List.sum_cons,List.flatten_cons] at *
      rw [List.getElem?_append_right (by omega)]
      simpa only [Nat.add_assoc,Nat.add_sub_cancel_left] using result

theorem prefix_uniform (chunks : List (List α)) (index width : Nat)
    (bound : index ≤ chunks.length)
    (uniform : ∀ i, i < index → ∀ part, chunks[i]? = some part → part.length = width) :
    prefixSize chunks index = width*index := by
  induction index generalizing chunks with
  | zero => simp [prefixSize]
  | succ index ih =>
    cases chunks with
    | nil => simp at bound
    | cons head tail =>
      have first := uniform 0 (by omega) head rfl
      have later : ∀ i, i < index → ∀ part, tail[i]? = some part → part.length = width := by
        intro i inside part found
        exact uniform (i+1) (by omega) part found
      have previous :=  ih tail (by simpa using Nat.le_of_succ_le_succ bound) later
      simp only [prefixSize,List.take_succ_cons,List.map_cons,List.sum_cons]
      change head.length+prefixSize tail index = _
      rw [first,previous,Nat.mul_succ]
      omega

#print axioms flatten_lookup
end SPromote.Chunks
