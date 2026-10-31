import Lz4W.Paths.EEntrySetup

/-! [observed] The entry theorem has exactly the frozen EntrySlice type.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — join all entry cases without a caller size-limit premise.
-/
namespace Lz4W.Paths.E
open Split

/-- [observed] All argument sizes, empty/zero cases and successful scalar setup. -/
theorem entrySlice : EntrySlice := by
  intro c
  refine ⟨entry_oversize c,?_⟩
  by_cases over : Lz4Spec.maxBytes < c.args.n ∨ Lz4Spec.maxBytes < c.args.cap
  · obtain ⟨t,k,_,hk,he,_⟩ := entry_oversize c over
    exact Or.inr ⟨t,k,hk,he⟩
  · have limits : c.args.n ≤ Lz4Spec.maxBytes ∧ c.args.cap ≤ Lz4Spec.maxBytes := by omega
    by_cases hn : c.args.n = 0
    · exact Or.inr (entry_empty c hn limits.2)
    · by_cases hc : c.args.cap = 0
      · exact Or.inr (entry_zero_capacity c hn limits.1 hc)
      · exact Or.inl (entry_initialized c limits hn hc)

#print axioms entrySlice
end Lz4W.Paths.E
