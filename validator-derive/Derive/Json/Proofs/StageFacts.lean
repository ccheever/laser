import Derive.Json.Proofs.Cheap

/-! Generic list facts missing from the frozen Stage interface. These have
no JSON-specific definitions or invariants. Their cost is charged to this lane. -/
namespace Derive.Json.Proofs
open Derive

theorem outs_length {σ α β : Type} (S : Stage σ α β) (s : σ) (xs : List α) :
    (S.outs s xs).length = xs.length := by
  induction xs generalizing s with
  | nil => rfl
  | cons a xs ih => simp [Stage.outs, ih]

theorem outs_take {σ α β : Type} (S : Stage σ α β) (s : σ) (xs : List α) (i : Nat) :
    (S.outs s xs).take i = S.outs s (xs.take i) := by
  induction xs generalizing s i with
  | nil => simp [Stage.outs]
  | cons a xs ih => cases i <;> simp [Stage.outs, ih]

theorem outs_get {σ α β : Type} (S : Stage σ α β) (s : σ) (xs : List α)
    (i : Nat) (hi : i < xs.length) :
    (S.outs s xs)[i]'(by rw [outs_length]; exact hi) =
      S.out ((xs.take i).foldl S.step s) xs[i] := by
  induction xs generalizing s i with
  | nil => simp at hi
  | cons a xs ih =>
    cases i with
    | zero => rfl
    | succ i => simpa [Stage.outs] using ih (S.step s a) i (by simpa using hi)

theorem range_getD_take {α : Type} (xs : List α) (pad : α) (i : Nat)
    (hi : i ≤ xs.length) :
    (List.range i).map (fun j => xs.getD j pad) = xs.take i := by
  apply List.ext_getElem
  · simp [List.length_take, Nat.min_eq_left hi]
  · intro j hj hj'
    have hji : j < i := by simpa using hj
    have hjx : j < xs.length := by omega
    simp [List.getD_eq_getElem?_getD, List.getElem?_eq_getElem hjx]

theorem packed_fold (ps : packedScanStatement) {α : Type} {W : Nat}
    (step : Bool → α → Bool) (xs : List α) (pad : α) (c : Bool) (S : BitVec W)
    (hlen : xs.length = W) (hs : PackedScan W step (fun i => xs.getD i pad) c S)
    (i : Nat) (hi : i < W) :
    S.getLsbD i = (xs.take i).foldl step c := by
  rw [ps _ _ _ _ _ _ hs i hi, range_getD_take xs pad i (by omega)]

end Derive.Json.Proofs
