-- @ref LLP 0049.017.011#forwarding-facts-through-edits
import Controls
namespace Difference
open ArmBlock Laser.Portable Elm.Trail
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000

-- The next group starts with 1. The surviving 1 must pop even though
-- 2 remains in the vacated slot. A stale 2 would append all four words.
abbrev staleAfterPop (body : LinkedEntry) (alt : Words) :=
  let start := [(8192,1),(8196,2)]
  difference body alt [1,2,2,1,3,4,5] (pack 7 3) (pack 7 5)
    (start++[(8192,3),(8196,4),(8200,5)])
    (start++[(8196,1),(8200,3),(8204,4),(8208,5)])

theorem survivor : staleAfterPop writer wrongTop := by decide +kernel
theorem survivorAgain : staleAfterPop Fir.Trail.writer wrongTopAgain := by decide +kernel

-- The last append hides a dropped store. Final memory and packet agree.
abbrev lostSecond (body : LinkedEntry) (alt : Words) :=
  difference body alt [1,2,2,3] (pack 4 2) (pack 4 2)
    [(8192,1),(8196,2),(8196,3)] [(8192,1),(8196,3)]

theorem both : lostSecond writer lost ∧
    ∀ (m : Memory) p, applyWrites m [(8192,1),(8196,2),(8196,3)] p =
      applyWrites m [(8192,1),(8196,3)] p := by
  refine ⟨by decide +kernel,?_⟩
  intro m p
  by_cases same : p = 8196 <;> simp [applyWrites,update,same]

theorem bothAgain : lostSecond Fir.Trail.writer lostAgain := by decide +kernel

#print axioms survivor
#print axioms survivorAgain
#print axioms both
#print axioms bothAgain

-- A later zero is a value. It overrides any earlier writes to p.
theorem lastZero (e : Env) (p : Nat) (before : Writes) :
    (Edit.replay e (before ++ [(p,7),(p,0)])).read p = some 0 := by
  forward_read

-- An uninitialized location becomes readable exactly when it aliases
-- the edit. No separation premise is supplied to the tactic.
theorem alias (e : Env) (p q : Nat) (absent : e.read q = none) :
    (Edit.replay e [(p,0)]).read q = none ↔ q ≠ p := by
  forward_read
  by_cases h : q = p <;> simp [h,absent]

#print axioms lastZero
#print axioms alias
end Difference
