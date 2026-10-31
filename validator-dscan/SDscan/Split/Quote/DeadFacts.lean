import SDscan.Split.Quote.Dead

/-! [observed] Finite liveness endpoints and all source-word checks. These
facts are about the declared read/write masks; semantic transport is separate.
-- @ref LLP 0002.003#34-producers — check the full control-flow closure of the scratch demand.
-/
namespace SDscan.Split.Quote.Dead
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem hit_dead : live 3677 = 0 := by decide +kernel
theorem refusal_dead : live 761 = 0 := by decide +kernel

theorem checked_first : ∀ j : Fin 35, chunk j.val = true := by decide +kernel
theorem checked_last : ∀ j : Fin 34, chunk (35+j.val) = true := by decide +kernel

theorem checked (j : Fin 69) : chunk j.val = true := by
  by_cases first : j.val < 35
  · exact checked_first ⟨j.val,first⟩
  · simpa only [Nat.add_sub_of_le (by omega : 35 ≤ j.val)] using checked_last ⟨j.val-35,by have := j.isLt; omega⟩

#print axioms hit_dead
#print axioms checked
end SDscan.Split.Quote.Dead
