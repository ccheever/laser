import STune.Checks

/-! [inferred] Total lookup interface to all checked literal sites. These are
finite certificate facts, not an unproved assertion that the checker simulates
execution. Semantic lifting is the task of the four frozen rows.
-- @ref LLP 0002.003#34-producers — expose every checked site without a producer premise.
-/
namespace STune.Sound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal

theorem checked (index : Nat) (bound : index < 6027) : Checker.check index = true := by
  have blockBound : index/64 < 95 := by omega
  have checked := Array.all_eq_true.mp Checks.chunks (index/64) (by simpa using blockBound)
  rw [Array.getElem_range] at checked
  have offsetBound : index%64 < min 64 (6027-64*(index/64)) := by omega
  have found := Array.all_eq_true.mp checked (index%64) (by simpa using offsetBound)
  rw [Array.getElem_range] at found
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using found

theorem step (index : Nat) (bound : index < 6027) :
    point (index+1) = point index+(if kept index then 1 else 0) := by
  have all := checked index bound
  simp only [Checker.check,Bool.and_eq_true,decide_eq_true_eq] at all
  omega

theorem target_bound (index : Nat) (bound : index < 6027) (retained : kept index = true) :
    point index < 4419 := by
  have all := checked index bound
  simp only [Checker.check,Bool.and_eq_true,retained,Bool.not_true,Bool.false_or,decide_eq_true_eq] at all
  omega

theorem root : point 0 = 0 := by decide +kernel
theorem finish : point 6027 = 4419 := by decide +kernel

theorem monotone (i j : Nat) (ordered : i ≤ j) (bound : j ≤ 6027) : point i ≤ point j := by
  induction ordered with
  | refl => exact Nat.le_refl _
  | @step j ordered ih =>
    have next := step j (by omega)
    have previous := ih (by omega)
    change point i ≤ point (j+1)
    split at next <;> omega

theorem prefix_covered (stop : Nat) (bound : stop ≤ 6027) (target : Nat) (inside : target < point stop) :
    ∃ source, source < stop ∧ kept source = true ∧ point source = target := by
  induction stop with
  | zero => rw [root] at inside; omega
  | succ stop ih =>
    change target < point (stop+1) at inside
    have growth := step stop (by omega)
    by_cases old : target < point stop
    · obtain ⟨source,before,retained,mapped⟩ := ih (by omega) old
      exact ⟨source,by omega,retained,mapped⟩
    · have retained : kept stop = true := by
        cases selected : kept stop with
        | true => rfl
        | false => simp only [selected,Bool.false_eq_true,↓reduceIte,Nat.add_zero] at growth; omega
      rw [retained] at growth
      simp only [↓reduceIte] at growth
      exact ⟨stop,by omega,retained,by omega⟩

theorem target_covered (target : Nat) (inside : target < 4419) :
    ∃ source, source < 6027 ∧ kept source = true ∧ point source = target := by
  apply prefix_covered 6027 (Nat.le_refl _) target
  rw [finish]
  exact inside

theorem relative (base : Addr) (index : Nat) (offset : Addr) :
    (base+BitVec.ofNat 64 (4*point index))+displacement index offset =
      base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) := by
  unfold displacement
  bv_omega

#print axioms checked
end STune.Sound
