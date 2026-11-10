import Derive.Proofs.Trace

namespace Derive.Proofs
variable {α : Type}

theorem block_list (pad : α) (input : Array α) (off : Nat) :
    (Bulk.block pad input off).toList =
      (input.toList.drop off).take 64 ++
        List.replicate (64 - (input.size - off)) pad := by
  apply List.ext_getElem
  · simp; omega
  · intro i h₁ h₂
    simp only [Bulk.block, Vector.toList_ofFn, List.getElem_ofFn]
    by_cases hi : off + i < input.size
    · rw [List.getElem_append_left]
      · rw [List.getElem_take, List.getElem_drop]
        simp [Array.getD, hi]
      · simp at h₁ ⊢; omega
    · rw [List.getElem_append_right]
      · simp [List.getElem_replicate, Array.getD, hi]
      · simp; omega

theorem block_padding (pad : α) (input : Array α) (off i : Nat)
    (hi : i < 64) (hr : min (input.size - off) 64 ≤ i) :
    (Bulk.block pad input off)[i] = pad := by
  simp only [Bulk.block, Vector.getElem_ofFn]
  have : ¬ off + i < input.size := by omega
  simp [Array.getD, this]

/-- Restrict the fixed-width filter to the genuine prefix. -/
theorem filter_range_prefix (p : Nat → Bool) (r w : Nat) (hr : r ≤ w) :
    (List.range w).filter (fun i => decide (i < r) && p i) = (List.range r).filter p := by
  induction w with
  | zero =>
    have : r = 0 := by omega
    subst r
    rfl
  | succ w ih =>
    by_cases h : r ≤ w
    · simp [List.range_succ, List.filter_append, ih h, show ¬ w < r by omega]
    · have : r = w + 1 := by omega
      subst r
      rw [List.filter_congr (q := p)]
      intro i hi
      simp only [List.mem_range] at hi
      simp [hi]

end Derive.Proofs

namespace Derive.Proofs
variable {σ α : Type}

theorem block_prefix (pad : α) (input : Array α) (off : Nat) :
    (Bulk.block pad input off).toList.take (min (input.size - off) 64) =
      (input.toList.drop off).take 64 := by
  rw [block_list, List.take_append]
  simp [List.take_take, Nat.min_comm]

theorem take_getD (xs : List α) (pad : α) (r i : Nat) (hi : i < r) :
    (xs.take r).getD i pad = xs.getD i pad := by
  simp only [List.getD, List.getElem?_take]
  simp [hi]

theorem mask_positions (hextract : extractStatement) (R : Serial σ α)
    (s : σ) (pad : α) (blk : Vector α 64) (r off : Nat) (hr : r ≤ 64)
    (idx : Bulk.Mask) (acc : Array (BitVec 32)) (hoff : off + 64 ≤ 2^32)
    (hidx : ∀ i, i < 64 → idx.getLsbD i =
      (decide (i < r) && R.emit ((blk.toList.take i).foldl R.step s) (blk.toList.getD i pad))) :
    (Bulk.extract (BitVec.ofNat 32 off) idx acc).toList.map BitVec.toNat =
      acc.toList.map BitVec.toNat ++ positions R s off (blk.toList.take r) := by
  have ho : off < 2^32 := by omega
  have hob : (BitVec.ofNat 32 off).toNat = off := by simp [Nat.mod_eq_of_lt ho]
  rw [hextract _ _ _ (by simpa [hob] using hoff), hob]
  congr 1
  rw [positions_range R _ pad]
  have hl : (blk.toList.take r).length = r := by simp; omega
  rw [hl]
  have hf : (List.range 64).filter (idx.getLsbD ·) =
      (List.range r).filter (fun i => R.emit ((blk.toList.take i).foldl R.step s) (blk.toList.getD i pad)) := by
    rw [List.filter_congr (fun i hi => hidx i (List.mem_range.mp hi))]
    exact filter_range_prefix _ _ _ hr
  rw [hf]
  congr 1
  apply List.filter_congr
  intro i hi
  have hir := List.mem_range.mp hi
  simp only [List.take_take, Nat.min_eq_left (Nat.le_of_lt hir), take_getD _ _ _ _ hir]

end Derive.Proofs
