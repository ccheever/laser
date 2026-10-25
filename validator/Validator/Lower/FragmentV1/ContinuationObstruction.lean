import Validator.Lower.FragmentV1.Continuations

/-!
[observed] Different injected tails safely return different consumed counts.
These source tests remain true; StateRel v2 no longer admits arbitrary tails,
so the former no_simulation conclusions have been removed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove the exact obstruction before claiming an instance.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace ContinuationObstruction

def counts (n : Nat) : List Expr :=
  [.lit (.bits .w64 0), .lit (.bits .w64 0), .lit (.bits .w64 (BitVec.ofNat 64 n))]

def injected (ir : Config) (n : Nat) : Config :=
  {ir with todo := [.stmt .skip, .stmt (.ret (counts n))]}

def result (ir : Config) (n : Nat) : Result :=
  ⟨.returned [.bits .w64 0, .bits .w64 0, .bits .w64 (BitVec.ofNat 64 n)],
    {ir with todo := []}⟩

def observation (n : Nat) : Observation := ⟨0,0,n,.tokens []⟩

def ResultShape (ir : Config) : Prop :=
  ir.frame.results = [.int .w64 .unsigned .size,
    .int .w64 .unsigned .size, .int .w64 .unsigned .size] ∧ ir.callers = []

theorem runs (p : Program) (ir : Config) (n : Nat) (h : ResultShape ir) :
    run p 2 (injected ir n) = result ir n := by
  rcases h with ⟨hr, hc⟩
  simp [injected, result, counts, run, step, perform, performStmt, Showcase.FragmentV1.evalList, Showcase.FragmentV1.eval,
    returnValues, hr, hc, Ty.accepts, show (Width.w64 == Width.w64) = true by rfl, pure, bind, Except.bind, Except.pure]

theorem safe (p : Program) (a : EntryInput) (ir : Config) (n : Nat) (h : ResultShape ir) :
    AccessSafe p a 2 (injected ir n) := by
  rcases h with ⟨hr, hc⟩
  simp [AccessSafe, injected, counts, step, perform, performStmt, Showcase.FragmentV1.evalList, Showcase.FragmentV1.eval,
    returnValues, hr, hc, Ty.accepts, show (Width.w64 == Width.w64) = true by rfl, SafeTransition, pure, bind, Except.bind, Except.pure]

theorem observed (a : EntryInput) (ir : Config) (n : Nat)
    (hn : n < 2^64) (ha : n ≤ a.n) :
    observeResult a (result ir n) = some (observation n) := by
  have hv : (BitVec.ofNat 64 n).toNat = n := Nat.mod_eq_of_lt hn
  change observeChecked a ir.state.mem ir.state.initialized 0 0 (BitVec.ofNat 64 n).toNat =
    some (observation n)
  rw [hv]
  simp [observeChecked, observedInitialized, Showcase.FragmentV1.observe, observation, ha]

#print axioms runs
#print axioms observed
end ContinuationObstruction
end Validator.Lower.FragmentV1
