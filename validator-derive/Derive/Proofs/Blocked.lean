import Derive.Proofs.BlockData
import Derive.Proofs.Compaction

/-! [inferred] The block induction is independent of the compaction implementation. -/
namespace Derive.Proofs
variable {σ α κ τ : Type}

/-- Finalize a block-driver result in the same way as `Bulk.run`. -/
def finishLoop (finish : κ → Bool → Bool) :
    Option (κ × Array (BitVec 32)) → Option (List Nat)
  | none => none
  | some (c, out) => if finish c !out.isEmpty then some (out.toList.map BitVec.toNat) else none

/-- Serial execution from an intermediate state and output accumulator. -/
def finishSerial (R : Serial σ α) (s : σ) (off : Nat) (acc : List Nat) (xs : List α) :
    Option (List Nat) :=
  if R.accept (xs.foldl R.step s) then some (acc ++ positions R s off xs) else none

theorem blocked_loop (hextract : extractStatement)
    (R : Serial σ α) (failed emitted : σ → Bool) (rel : κ → σ → Prop)
    (pad : α) (π : σ → τ) (f : Bulk.BlockStep κ α) (finish : κ → Bool → Bool)
    (href : BlockRefines R failed rel pad f) (hpad : PadNeutral R pad π)
    (hsticky : ∀ s a, failed s = true → failed (R.step s a) = true)
    (hrefuse : ∀ s, failed s = true → R.accept s = false)
    (hπ : ∀ s t, π s = π t → failed s = failed t ∧ emitted s = emitted t ∧ R.accept s = R.accept t)
    (hemit : ∀ s a, emitted (R.step s a) = (emitted s || R.emit s a))
    (hfinish : ∀ c s, rel c s → failed s = false → finish c (emitted s) = R.accept s)
    (input : Array α) (hn : input.size + 64 ≤ 2^32) (n : Nat) :
    ∀ (off : Nat) (s : σ) (c : κ) (acc : Array (BitVec 32)),
      (input.size - off + 63) / 64 = n → rel c s → failed s = false →
      emitted s = !acc.isEmpty →
      finishLoop finish (Bulk.loop pad f input n off c acc) =
        finishSerial R s off (acc.toList.map BitVec.toNat) (input.toList.drop off) := by
  induction n with
  | zero =>
    intro off s c acc hnblocks hrel hfail hem
    have hnil : input.toList.drop off = [] := by
      apply List.eq_nil_iff_length_eq_zero.mpr
      simp
      omega
    simp [Bulk.loop, finishLoop, finishSerial, hnil, positions, ← hem, hfinish c s hrel hfail]
  | succ n ih =>
    intro off s c acc hnblocks hrel hfail hem
    let tail := input.toList.drop off
    let chunk := tail.take 64
    let blk := Bulk.block pad input off
    let r := min (input.size - off) 64
    let after := blk.toList.foldl R.step s
    let actual := chunk.foldl R.step s
    have hremain : 0 < input.size - off := by omega
    have hr : 0 < r := by dsimp [r]; omega
    have hr64 : r ≤ 64 := Nat.min_le_right _ _
    have hcall := href c s blk r hr hr64 hrel hfail (block_padding pad input off)
    change (f c blk (Bulk.validMask r)).2.2 = failed after ∧
      (failed after = false → rel (f c blk (Bulk.validMask r)).1 after) ∧ _ at hcall
    have hvalid : Bulk.validMask (input.size - off) = Bulk.validMask r := by
      simp [Bulk.validMask, r, Nat.min_assoc]
    have hafter : π after = π actual := by
      dsimp [after, blk]
      rw [block_list, List.foldl_append]
      exact pad_fold R pad π hpad _ _
    have hsame := hπ after actual hafter
    have hprefix : blk.toList.take r = chunk := block_prefix pad input off
    have hoff : off + 64 ≤ 2^32 := by omega
    have hout := mask_positions hextract R s pad blk r off hr64
      (f c blk (Bulk.validMask r)).2.1 acc hoff hcall.2.2
    rw [hprefix] at hout
    have hema : emitted actual = (emitted s || !(positions R s off chunk).isEmpty) :=
      emitted_positions R emitted hemit chunk s off
    simp only [Bulk.loop, hvalid]
    change finishLoop finish (if (f c blk (Bulk.validMask r)).2.2 then none else _) = _
    rw [hcall.1]
    cases hf : failed after with
    | true =>
      have hfa : failed actual = true := hsame.1.symm.trans hf
      have hft : failed (tail.foldl R.step s) = true := by
        rw [← List.take_append_drop 64 tail, List.foldl_append]
        exact failed_fold R failed hsticky _ actual hfa
      simp only [↓reduceIte, finishLoop, finishSerial]
      rw [show R.accept ((input.toList.drop off).foldl R.step s) = false from hrefuse _ hft]
      rfl
    | false =>
      have hrel' := hcall.2.1 hf
      have hacc : emitted after =
          !(Bulk.extract (BitVec.ofNat 32 off) (f c blk (Bulk.validMask r)).2.1 acc).isEmpty := by
        rw [hsame.2.1, hema, hem]
        have heq := congrArg (fun xs => !xs.isEmpty) hout
        have happ (a b : List Nat) : (!(a ++ b).isEmpty) = (!a.isEmpty || !b.isEmpty) := by
          cases a <;> cases b <;> rfl
        rw [happ] at heq
        simpa only [List.isEmpty_map, Array.isEmpty_toList] using heq.symm
      by_cases hlast : input.size - off ≤ 64
      · have hn0 : n = 0 := by omega
        subst n
        have hchunk : chunk = tail := List.take_of_length_le (by simpa [tail] using hlast)
        simp only [Bool.false_eq_true, ↓reduceIte, Bulk.loop, finishLoop]
        rw [← hacc, hfinish _ _ hrel' hf, hsame.2.2]
        simp only [finishSerial]
        dsimp [actual]
        change _ = if R.accept (tail.foldl R.step s) then some (_ ++ positions R s off tail) else none
        rw [← hchunk]
        split
        · exact congrArg some hout
        · rfl
      · have hn' : (input.size - (off + 64) + 63) / 64 = n := by omega
        have hblk : blk.toList = chunk := by
          dsimp [blk]
          rw [block_list]
          simp [show 64 - (input.size - off) = 0 by omega, chunk, tail]
        have hafter' : after = actual := by
          change blk.toList.foldl R.step s = chunk.foldl R.step s
          rw [hblk]
        simp only [Bool.false_eq_true, ↓reduceIte]
        rw [ih (off + 64) after _ _ hn' hrel' hf hacc]
        rw [hout, hafter']
        unfold finishSerial
        have hdrop : input.toList.drop (off + 64) = tail.drop 64 := by
          simp [tail, List.drop_drop]
        rw [hdrop]
        have hlen : chunk.length = 64 := by simp [chunk, tail]; omega
        have ht : tail = chunk ++ tail.drop 64 := (List.take_append_drop 64 tail).symm
        have htstate : tail.foldl R.step s = (tail.drop 64).foldl R.step actual := by
          conv => lhs; rw [ht, List.foldl_append]
        have htpos : positions R s off tail = positions R s off chunk ++
            positions R actual (off + 64) (tail.drop 64) := by
          conv => lhs; rw [ht, positions_append, hlen]
        change (if R.accept ((tail.drop 64).foldl R.step actual) then some _ else none) =
          if R.accept (tail.foldl R.step s) then some (_ ++ positions R s off tail) else none
        rw [htstate, htpos]
        simp [List.append_assoc]

/-- The only separate library dependency is ordered mask compaction. -/
theorem blocked_of_extract (hextract : extractStatement) : blockedStatement := by
  intro σ α κ τ R failed emitted rel pad π c₀ f finish href hpad hsticky hrefuse hπ
    hem₀ hemit hfinish hrel hfail xs hlen
  have h := blocked_loop hextract R failed emitted rel pad π f finish href hpad hsticky
    hrefuse hπ hemit hfinish xs.toArray (by simpa using hlen)
    ((xs.length + 63) / 64) 0 R.init c₀ #[] (by simp) hrel hfail (by simpa using hem₀)
  change finishLoop finish (Bulk.loop pad f xs.toArray _ 0 c₀ #[]) = _
  simp only [List.size_toArray]
  rw [h]
  simp only [List.toList_toArray, List.drop_zero, finishSerial,
    List.map_nil, List.nil_append, Serial.run, scan_positions]

/-- (h): complete blocked refinement, including compaction and finalization. -/
theorem lemma_h : blockedStatement := blocked_of_extract lemma_g

end Derive.Proofs
