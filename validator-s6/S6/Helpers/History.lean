import S6.Helpers.ScopedReplay

-- @ref LLP 0002.003.001#8-the-s6-pilot — finite source loop histories compose independently of the private IR temporaries.
namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {loans writes : List String} {ls : List Layout} {p : Surface.Program}
variable {condition rankExpr : Surface.Expr} {invariant : List Surface.Expr} {body : List Surface.Stmt}

inductive LoopHistory (loans writes : List String) (ls : List Layout) (p : Surface.Program)
    (condition : Surface.Expr) (invariant : List Surface.Expr) (rankExpr : Surface.Expr) (body : List Surface.Stmt) :
    Surface.Context → Nat → Surface.Context → Nat → Prop where
  | refl : LoopHistory loans writes ls p condition invariant rankExpr body ctx rank ctx rank
  | snoc (prior : LoopHistory loans writes ls p condition invariant rankExpr body first firstRank ctx rank)
      (test : PureValue (loans := loans) ls p ctx condition (.bool true))
      (measure : PureValue (loans := loans) ls p ctx rankExpr (Val.nat .size rank))
      (small : rank < 2^64)
      (run : TemplateReplay (writes := writes) (loans := loans) ls p body ctx mode next)
      (back : mode = .normal ∨ mode = .continueLoop)
      (checked : PureClauses (loans := loans) ls p next invariant) (less : nextRank < rank) :
      LoopHistory loans writes ls p condition invariant rankExpr body first firstRank next nextRank

theorem LoopHistory.precompose
    (history : LoopHistory loans writes ls p condition invariant rankExpr body first firstRank last lastRank)
    (valid : (decide ((firstRank : Int) < 0) || previous.any (fun old => ((firstRank : Int) >= old))) = false)
    (tail : ∀ prev, (decide ((lastRank : Int) < 0) || prev.any (fun old => ((lastRank : Int) >= old))) = false →
      LoopReplay (writes := writes) (loans := loans) ls p condition invariant rankExpr body rest prev last flow final) :
    LoopReplay (writes := writes) (loans := loans) ls p condition invariant rankExpr body rest previous first flow final := by
  induction history with
  | refl => exact tail _ valid
  | @snoc ctx rank mode next nextRank prior test measure small run back checked less ih =>
    apply ih
    intro prev allowed
    apply LoopReplay.next test measure (size_asInt rank small) allowed run back checked
    apply tail (some (rank : Int))
    change (decide ((nextRank : Int) < 0) || decide ((nextRank : Int) >= (rank : Int))) = false
    simp [show ¬ ((nextRank : Int) < 0) by omega,show ¬ ((nextRank : Int) >= (rank : Int)) by omega]

theorem LoopHistory.stop
    (history : LoopHistory loans writes ls p condition invariant rankExpr body first firstRank last lastRank)
    (test : PureValue (loans := loans) ls p last condition (.bool false))
    (tail : TemplateReplay (writes := writes) (loans := loans) ls p rest last flow final) :
    LoopReplay (writes := writes) (loans := loans) ls p condition invariant rankExpr body rest none first flow final := by
  apply history.precompose (by simp)
  intro prev valid
  exact LoopReplay.stop test tail

#print axioms LoopHistory.precompose
#print axioms LoopHistory.stop
end S6.Pilot.ScopedReplay
