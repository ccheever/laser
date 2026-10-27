import S6.SurfaceCondition

-- @ref LLP 0002.003#4-sequence-gates-and-cost — generic S6 completion transfer for prepared loops.
namespace S6.Surface

/-- A finite IR loop history records only the tested source cursor. It says
nothing about whether any source execution already exists. -/
inductive Prefix (test : Nat → Bool) (start : Nat) : Nat → Prop where
  | refl : Prefix test start start
  | snoc (prior : Prefix test start cursor) (positive : test cursor = true) :
      Prefix test start (cursor+1)

/-- Structured-control simulation: a finite prepared-loop history gives an
actual source derivation. Expression and body rules are supplied per construct;
source completion is the conclusion, never a hypothesis. -/
theorem structured_while_prefix (test : Nat → Bool) (states : Nat → Context)
    (history : Prefix test start finish)
    (tests : ∀ i, test i = true → eval layouts p fuel (states i) condition = .ok (.bool true))
    (bodies : ∀ i, test i = true → ErasedExec layouts p body (states i) .normal (states (i+1))) :
    ErasedExec layouts p (.loop condition inv rank body :: rest) (states finish) flow final →
    ErasedExec layouts p (.loop condition inv rank body :: rest) (states start) flow final := by
  induction history with
  | refl => exact id
  | snoc prior positive ih =>
    intro suffix
    exact ih (.loopTrue (tests _ positive) (bodies _ positive) suffix)

#print axioms structured_while_prefix
end S6.Surface
