import Derive.Json.Cert
import Lean.Elab.Tactic.Omega
import Init.Data.BitVec.Decidable

/-! Kernel-checked finite obligations for the frozen D1 statements. -/
namespace Derive.Json.Proofs
open Derive Derive.Json Derive.Json.Block Derive.Json.Cert Derive.Bulk

set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem staging : O1_staging := by intro s b; rfl

theorem emission : O1_emit := by intro s b; rfl

theorem monoids : O2_monoids := by
  refine ⟨?_, ?_, ?_⟩
  · constructor
    · rfl
    · intro a; rfl
    · intro m n l k _ _ _; rfl
    · intro m n o l k j _ _ _ _
      rcases m with ⟨m₀, m₁⟩; rcases n with ⟨n₀, n₁⟩; rcases o with ⟨o₀, o₁⟩
      cases m₀ <;> cases m₁ <;> cases n₀ <;> cases n₁ <;> cases o₀ <;> cases o₁ <;> rfl
    · intro m l _ _; rfl
    · intro m l _ _
      rcases m with ⟨m₀, m₁⟩; cases m₀ <;> cases m₁ <;> rfl
    · intro s; cases s <;> rfl
    · intro s m n l k _ _ _; cases s <;> rfl
    · intro s a
      by_cases h : a = backslash <;> cases s <;> simp [certA, BoolMap.apply, stageA, h]
  · constructor
    · rfl
    · intro a; rfl
    · intro m n l k _ _ _; rfl
    · intro m n o l k j _ _ _ _; cases m <;> cases n <;> cases o <;> rfl
    · intro m l _ _; cases m <;> rfl
    · intro m l _ _; cases m <;> rfl
    · intro s; cases s <;> rfl
    · intro s m n l k _ _ _; cases s <;> cases m <;> cases n <;> rfl
    · intro s a; cases s <;> cases a.2 <;> rfl
  · constructor
    · rfl
    · intro a; rfl
    · intro m n l k _ _ _; rfl
    · intro m n o l k j _ _ _ _
      apply Prod.ext <;> simp [certD, Bool.or_assoc]
    · intro m l _ _; simp [certD]
    · intro m l _ _; simp [certD]
    · intro s; simp [certD]
    · intro s m n l k _ _ _; apply Prod.ext <;> simp [certD, Bool.or_assoc]
    · intro s a; rfl

theorem window : O3_window := by
  constructor
  · rfl
  · intro w a hw
    cases w with
    | nil => simp [certC] at hw
    | cons x xs =>
      cases xs with
      | nil => rfl
      | cons y ys => simp [certC] at hw

theorem predecessor : O6_predecessor := by
  intro n c
  constructor
  · intro _; cases c <;> simp
  · intro i hi
    have hne : i + 1 ≠ 0 := by omega
    have heq : i + 1 - 1 = i := by omega
    cases c <;> simp [hi, heq]
    all_goals exact (BitVec.getLsbD_eq_getElem (by omega)).symm

theorem lanes : O7_lane := by unfold O7_lane; decide

theorem padding : O8_padding := by
  intro s
  rcases s with ⟨e, i, b, f, a⟩
  cases e <;> cases i <;> cases b <;> cases f <;> cases a <;> decide

theorem finishing : O10_finish := by
  refine ⟨?_, ?_, ?_, rfl, ?_, ?_, ?_, rfl⟩
  · intro s a h; simp [step, h]
  · intro s h; simp [accept, h]
  · intro s t h
    have hi : s.inside = t.inside := congrArg Prod.fst h
    have hf : s.failed = t.failed := congrArg (fun p => p.2.1) h
    have ha : s.any = t.any := congrArg (fun p => p.2.2) h
    exact ⟨hf, ha, by simp [accept, hi, hf, ha]⟩
  · intro s a; rfl
  · intro c s hr hf; simp [finish, accept, hr.2.1, hf]
  · exact ⟨rfl, rfl, by intro _; rfl⟩

end Derive.Json.Proofs
