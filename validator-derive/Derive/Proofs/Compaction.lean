import Derive.Cert

/-! [inferred] Ordered extraction via a decreasing list of represented set lanes. -/
namespace Derive.Proofs

def msbPositions (r : Bulk.Mask) : List Nat := (List.range 64).filter r.getMsbD

theorem clear_mask_bit (k i : Nat) (hi : i < 64) :
    (0x7FFFFFFFFFFFFFFF#64 >>> k).getMsbD i = decide (k < i) := by
  have hc : 0x7FFFFFFFFFFFFFFF#64 = BitVec.allOnes 64 >>> 1 := by decide
  rw [hc, BitVec.getMsbD_eq_getLsbD]
  simp only [BitVec.getLsbD_ushiftRight, BitVec.getLsbD_allOnes]
  apply Bool.eq_iff_iff.mpr
  simp
  omega

theorem filter_first (p : Nat → Bool) (n k : Nat) (hk : k < n)
    (hp : p k = true) (hbefore : ∀ i, i < k → p i = false) :
    (List.range n).filter p = k ::
      (List.range n).filter (fun i => p i && decide (k < i)) := by
  let rest := (List.range (n - (k + 1))).map (k + 1 + ·)
  have split : List.range n = List.range k ++ k :: rest := by
    calc
      List.range n = List.range (k + ((n - (k + 1)) + 1)) := by congr 1; omega
      _ = List.range k ++ (List.range ((n - (k + 1)) + 1)).map (k + ·) := List.range_add
      _ = List.range k ++ k :: rest := by
        rw [List.range_succ_eq_map]
        simp [rest, List.map_map, Function.comp_def, Nat.add_comm, Nat.add_left_comm]
  have hpf : (List.range k).filter p = [] := by
    apply List.filter_eq_nil_iff.mpr
    intro i hi
    simp [hbefore i (List.mem_range.mp hi)]
  have hqf : (List.range k).filter (fun i => p i && decide (k < i)) = [] := by
    apply List.filter_eq_nil_iff.mpr
    intro i hi
    have : ¬ k < i := by have := List.mem_range.mp hi; omega
    simp [this]
  have hr : rest.filter (fun i => p i && decide (k < i)) = rest.filter p := by
    apply List.filter_congr
    intro i hi
    obtain ⟨j, hj, rfl⟩ := List.mem_map.mp hi
    simp only [List.mem_range] at hj
    simp [show k < k + 1 + j by omega]
  rw [split]
  simp [List.filter_append, hp, hpf, hqf, hr]

theorem msbPositions_step (r : Bulk.Mask) (hr : r ≠ 0#64) :
    msbPositions r = r.clz.toNat ::
      msbPositions (r &&& (0x7FFFFFFFFFFFFFFF#64 >>> r.clz.toNat)) := by
  have hk : r.clz.toNat < 64 := by
    have h := BitVec.clz_lt_iff_ne_zero.mpr hr
    simpa [BitVec.lt_def] using h
  have hp : r.getMsbD r.clz.toNat = true := by
    rw [BitVec.getMsbD_eq_getLsbD]
    simp only [hk, decide_true, Bool.true_and]
    exact BitVec.getLsbD_true_clz_of_ne_zero (by decide) hr
  have hbefore : ∀ i, i < r.clz.toNat → r.getMsbD i = false := by
    intro i hi
    rw [← BitVec.getLsbD_reverse]
    apply BitVec.getLsbD_false_of_lt_ctz
    simpa only [← BitVec.clz_eq_reverse_ctz] using hi
  rw [msbPositions, filter_first _ _ _ hk hp hbefore]
  congr 1
  apply List.filter_congr
  intro i hi
  simp only [List.mem_range] at hi
  rw [BitVec.getMsbD_and, clear_mask_bit _ _ hi]

theorem msbPositions_zero : msbPositions (0#64) = [] := by
  apply List.filter_eq_nil_iff.mpr
  intro i hi
  simp

theorem extract_go (base : BitVec 32) (hbase : base.toNat + 64 ≤ 2^32)
    (fuel : Nat) (r : Bulk.Mask) (acc : Array (BitVec 32))
    (hlen : (msbPositions r).length ≤ fuel) :
    (Bulk.extract.go base fuel r acc).toList.map BitVec.toNat =
      acc.toList.map BitVec.toNat ++ (msbPositions r).map (base.toNat + ·) := by
  induction fuel generalizing r acc with
  | zero =>
    have he : msbPositions r = [] := List.eq_nil_iff_length_eq_zero.mpr (by omega)
    simp [Bulk.extract.go, he]
  | succ fuel ih =>
    by_cases hz : r = 0#64
    · subst r
      simp [Bulk.extract.go, msbPositions_zero]
    · have hs := msbPositions_step r hz
      have hk : r.clz.toNat < 64 := by
        have h := BitVec.clz_lt_iff_ne_zero.mpr hz
        simpa [BitVec.lt_def] using h
      have hlen' : (msbPositions (r &&& (0x7FFFFFFFFFFFFFFF#64 >>> r.clz.toNat))).length ≤ fuel := by
        rw [hs] at hlen
        simpa using hlen
      have hb : (base + r.clz.setWidth 32).toNat = base.toNat + r.clz.toNat := by
        rw [BitVec.toNat_add, BitVec.toNat_setWidth]
        have hk32 : r.clz.toNat < 2^32 := by omega
        rw [Nat.mod_eq_of_lt hk32, Nat.mod_eq_of_lt (by omega)]
      simp only [Bulk.extract.go, show (r == 0) = false by simpa using hz, Bool.false_eq_true, ↓reduceIte]
      rw [ih _ _ hlen', hs]
      simp [hb, List.append_assoc]

/-- (g): reverse/CLZ compaction preserves ordered, non-wrapping positions. -/
theorem lemma_g : extractStatement := by
  intro base m acc hbase
  have hlen : (msbPositions m.reverse).length ≤ 64 := by
    exact Nat.le_trans (List.length_filter_le _ _) (by simp)
  have h := extract_go base hbase 64 m.reverse acc hlen
  have hf : msbPositions m.reverse = (List.range 64).filter (m.getLsbD ·) := by
    apply List.filter_congr
    intro i hi
    exact BitVec.getMsbD_reverse
  simpa only [Bulk.extract, hf] using h

end Derive.Proofs
