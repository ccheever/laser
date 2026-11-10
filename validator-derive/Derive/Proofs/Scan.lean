import Derive.Proofs.FoldReduce
import Derive.Proofs.Trace

namespace Derive.Proofs
variable {σ α : Type}

theorem zipIdx_getD (xs : List α) (pad : α) :
    xs.zipIdx = (List.range xs.length).map (fun i => (xs.getD i pad, i)) := by
  apply List.ext_getElem
  · simp
  · intro i h₁ h₂
    have hi : i < xs.length := by simpa using h₁
    simp [List.getElem_zipIdx, List.getElem?_eq_getElem hi, List.getD]

theorem positions_zipIdx (R : Serial σ α) (xs : List α) (pad : α) (s : σ) :
    positions R s 0 xs =
      (xs.zipIdx.filter fun (a, i) => R.emit ((xs.take i).foldl R.step s) a).map (·.2) := by
  rw [positions_range R xs pad, zipIdx_getD xs pad, List.filter_map, List.map_map]
  simp [Function.comp_def]

/-- (b): all exclusive prefixes and their emitted positions agree. -/
theorem lemma_b : scanStatement := by
  intro σ α M R C h xs p hn hp
  have hs : ∀ i, i ≤ xs.length → R.before xs i = C.act R.init ((p i).reduce C) := by
    intro i hi
    have hlen : (p i).leaves.length ≤ C.N := by
      rw [hp i hi]
      exact Nat.le_trans (List.length_take_le _ _) (Nat.le_trans hi hn)
    have hf := lemma_a σ α M C R.step h (p i) R.init hlen
    simpa only [hp i hi, Serial.before] using hf
  refine ⟨hs, ?_⟩
  rw [scan_positions]
  simp only [List.nil_append]
  cases xs with
  | nil => rfl
  | cons a xs =>
    rw [positions_zipIdx R _ a]
    congr 1
    apply List.filter_congr
    intro ai hai
    have hi : ai.2 < (a :: xs).length := by
      simpa using List.snd_lt_add_of_mem_zipIdx hai
    rw [← hs ai.2 (Nat.le_of_lt hi)]
    rfl

end Derive.Proofs
