import Derive.Cert

/-! [inferred] Serial emission bookkeeping for the blocked-refinement proof. -/
namespace Derive.Proofs

variable {σ α τ : Type}

def positions (R : Serial σ α) : σ → Nat → List α → List Nat
  | _, _, [] => []
  | s, off, a :: xs =>
    (if R.emit s a then [off] else []) ++ positions R (R.step s a) (off + 1) xs

theorem scan_positions (R : Serial σ α) (xs : List α) (s : σ) (off : Nat) (acc : Array Nat) :
    R.scan s off acc xs = (xs.foldl R.step s, (acc.toList ++ positions R s off xs).toArray) := by
  induction xs generalizing s off acc with
  | nil => simp [Serial.scan, positions]
  | cons a xs ih =>
    simp only [Serial.scan, List.foldl_cons, positions]
    rw [ih]
    cases h : R.emit s a <;> simp [List.append_assoc]

theorem positions_append (R : Serial σ α) (xs ys : List α) (s : σ) (off : Nat) :
    positions R s off (xs ++ ys) = positions R s off xs ++
      positions R (xs.foldl R.step s) (off + xs.length) ys := by
  induction xs generalizing s off with
  | nil => simp [positions]
  | cons a xs ih => simp [positions, ih, List.append_assoc, Nat.add_comm, Nat.add_left_comm]

theorem positions_range (R : Serial σ α) (xs : List α) (pad : α) (s : σ) (off : Nat) :
    positions R s off xs =
      ((List.range xs.length).filter fun i =>
        R.emit ((xs.take i).foldl R.step s) (xs.getD i pad)).map (off + ·) := by
  induction xs generalizing s off with
  | nil => simp [positions]
  | cons a xs ih =>
    cases he : R.emit s a <;> simp [he, Function.comp_def, positions, List.range_succ_eq_map, List.filter_map, List.map_map, ih,
      Nat.add_comm, Nat.add_left_comm]

theorem pad_fold (R : Serial σ α) (pad : α) (π : σ → τ) (h : PadNeutral R pad π)
    (n : Nat) (s : σ) : π ((List.replicate n pad).foldl R.step s) = π s := by
  induction n generalizing s with
  | zero => rfl
  | succ n ih => simpa [List.replicate_succ] using (ih (R.step s pad)).trans (h s).2

theorem positions_pad (R : Serial σ α) (pad : α) (π : σ → τ) (h : PadNeutral R pad π)
    (n : Nat) (s : σ) (off : Nat) : positions R s off (List.replicate n pad) = [] := by
  induction n generalizing s off with
  | zero => rfl
  | succ n ih => simp [List.replicate_succ, positions, (h s).1, ih]

theorem failed_fold (R : Serial σ α) (failed : σ → Bool)
    (h : ∀ s a, failed s = true → failed (R.step s a) = true)
    (xs : List α) (s : σ) (hs : failed s = true) : failed (xs.foldl R.step s) = true := by
  induction xs generalizing s with
  | nil => exact hs
  | cons a xs ih => exact ih _ (h _ _ hs)

theorem emitted_positions (R : Serial σ α) (emitted : σ → Bool)
    (h : ∀ s a, emitted (R.step s a) = (emitted s || R.emit s a))
    (xs : List α) (s : σ) (off : Nat) :
    emitted (xs.foldl R.step s) = (emitted s || !(positions R s off xs).isEmpty) := by
  induction xs generalizing s off with
  | nil => simp [positions]
  | cons a xs ih =>
    rw [List.foldl_cons, ih _ (off + 1), h]
    cases he : R.emit s a <;> simp [positions, he]

end Derive.Proofs
