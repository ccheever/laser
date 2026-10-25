import Validator.Showcase.LexerCore.RootSplit.Contracts

/-! [inferred] Declaration recovery pays one deferred newline while resetting depth.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve both root ledgers at the snapshot boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
set_option maxHeartbeats 2000000

def resetState (s : LexState) : LexState :=
  {s with depth := 0,ntok := s.ntok+(if s.nref = 0 then 1 else 0)}

theorem ledger_reset (ledger : Ledger a s count) (depth : 0 < s.depth) : Ledger a (resetState s) count := by
  rcases ledger with ⟨⟨base,budget,future,credit⟩,reserve⟩
  have nonzero : s.depth ≠ 0 := by omega
  have oldPending : pendingNewline s = 1 := by simp [pendingNewline,nonzero]
  rw [oldPending] at budget future credit
  let used := if s.nref = 0 then 1 else 0
  have usedBound : used ≤ 1 := by dsimp [used]; split <;> omega
  refine ⟨?_,?_⟩
  · change s.base ≤ a.n ∧ s.ntok+used+(count-1)+0 ≤ 2*s.base ∧
      s.ntok+used+(count-1)+0+2*(a.n-s.base)+1 ≤ 2*a.n+1 ∧
      Credit a (s.ntok+used) ((count-1)+0+2*(a.n-s.base)+1)
    exact ⟨base,by omega,by omega,⟨by have := credit.1; omega,credit.2⟩⟩
  · intro zero
    have old := reserve zero
    rw [oldPending] at old
    change s.ntok+used+2*(count-1)+0 ≤ 2*s.base+1
    omega

#print axioms ledger_reset
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
