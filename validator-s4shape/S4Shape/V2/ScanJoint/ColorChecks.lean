import S4Shape.V2.ScanJoint.ColorState

-- @ref LLP 0002.003#118-s4-the-route — transfer the already-proved cursor rank and invariants to the literal color-loop annotation.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem target_checks (h : ScanProgress.Decimal.Facts a c pos finish)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    checkClauses c.frame c.state annotation.invariants = .ok none ∧
      checkClauses c.frame c.state annotation.rankChecks = .ok none ∧
      eval c.frame c.state annotation.rank = .ok (u64 (finish-pos)) := by
  exact ⟨ScanSplit.Quoted.clauses_transfer invariants_shape.symm
      (ScanProgress.Decimal.loop_invariants .whole h ordered bound),
    ScanSplit.Quoted.clauses_transfer rankchecks_shape.symm
      (ScanProgress.Decimal.loop_rankchecks .whole h ordered bound),
    by rw [rank_shape]; exact ScanProgress.Decimal.loop_rank .whole h ordered bound⟩

theorem admit_equal (h : Facts o f v pos finish) (bound : finish ≤ o.af.n) :
    admit o.af f.state.mem pos finish = admit o.av v.state.mem pos finish := by
  by_cases inside : pos < finish
  · simp only [admit,h.bytes pos (by omega)]
  · simp [admit,inside]

#print axioms target_checks
#print axioms admit_equal
end S4Shape.V2.ScanJoint.Quoted.Color
