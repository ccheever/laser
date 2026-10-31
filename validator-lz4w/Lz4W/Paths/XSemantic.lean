import Lz4W.Machine

/-! [observed] Slice X semantic helpers for bounded length extensions.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — preserve the frozen grammar.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

/-- [observed] Changing the parser limit preserves every result that fits both limits. -/
theorem extension_relimit (src : ByteArray) (limit other pos total len next : Nat)
    (h : Lz4Spec.extension src limit pos total = some (len, next))
    (hb : len ≤ other) :
    Lz4Spec.extension src other pos total = some (len, next) := by
  induction pos, total using Lz4Spec.extension.induct src limit with
  | case1 pos total hp b over =>
    simp only [b] at over
    rw [Lz4Spec.extension] at h
    simp_all
  | case2 pos total hp b over cont ih =>
    simp only [b] at over cont ih
    rw [Lz4Spec.extension] at h ⊢
    simp only [dite_eq_left hp, ite_eq_right over, ite_eq_left cont] at h
    have bounds := Lz4Spec.extension_bounds src limit (pos+1)
      (total + src[pos].toNat) len next h
    have hn : ¬total + src[pos].toNat > other := by omega
    simp only [dite_eq_left hp, ite_eq_right hn, ite_eq_left cont]
    exact ih h
  | case3 pos total hp b over cont =>
    simp only [b] at over cont
    rw [Lz4Spec.extension] at h ⊢
    simp only [dite_eq_left hp, ite_eq_right over, ite_eq_right cont] at h
    have he := Option.some.inj h
    have hn : ¬total + src[pos].toNat > other := by
      have := congrArg Prod.fst he
      omega
    simpa only [dite_eq_left hp, ite_eq_right hn, ite_eq_right cont] using h
  | case4 pos total hp =>
    rw [Lz4Spec.extension] at h
    simp [show ¬pos < src.size by omega] at h

/-- [observed] A refusal under remaining capacity either refuses at total capacity,
or returns a length that the next abstract phase refuses. -/
theorem extension_none_or_over (src : ByteArray) (small big pos total : Nat)
    (h : Lz4Spec.extension src small pos total = none) :
    Lz4Spec.extension src big pos total = none ∨
      ∃ len next, Lz4Spec.extension src big pos total = some (len, next) ∧ small < len := by
  cases hb : Lz4Spec.extension src big pos total with
  | none => exact Or.inl rfl
  | some pair =>
    obtain ⟨len, next⟩ := pair
    refine Or.inr ⟨len, next, rfl, ?_⟩
    by_cases hn : small < len
    · exact hn
    · have hc := extension_relimit src big small pos total len next hb (by omega)
      rw [h] at hc
      cases hc

#print axioms extension_relimit
#print axioms extension_none_or_over
end Lz4W.Paths.X
