import Validator.Showcase.LexerCore.RootRecovery.Recovered

/-!
[inferred] ScannedReady's conditional ledger is used exactly on the refusal
branch. Header arithmetic follows the old header and physical-line progress.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recovery ledger and header re-establishment.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

variable {a : EntryInput} {origin c : Config}

theorem scanned_arithmetic (scanned : ScannedReady a origin l s count depth refusal badCol) :
    s.nref < 20 ∧ 1 ≤ s.line ∧ s.line ≤ a.n ∧ s.line ≤ l.next ∧ s.base < l.next ∧
      l.next ≤ a.n ∧ depth ≤ s.base ∧ s.nref+1 ≤ s.line ∧ 1 ≤ badCol ∧ badCol ≤ a.n+1 := by
  rcases scanned with ⟨line,_,nref,lineEq,base,_,_,depth,_,colLow,colHigh,_⟩
  rcases line with ⟨header,inside,basePos,posFinish,finishNext,nextN,baseNext,_⟩
  have oldLine := header.1.2.2.2.1
  have oldRefLine := header.1.2.2.2.2.2.1
  have oldRef := header.1.2.2.1
  rw [nref,lineEq,base] at *
  omega

theorem recovered_root_invariant (scanned : ScannedReady a origin l s count depth refusal badCol)
    (nonzero : refusal ≠ 0) (small : s.nref+1 < 20)
    (current : Current a c (recovered l s depth) l.header.count)
    (stack : IndentStack a c a.scratch l.header.count l.next) :
    RootInvariant a c (recovered l s depth) l.header.count ∧ RecoveryReserve (recovered l s depth) l.header.count := by
  have facts := scanned_arithmetic scanned
  have ledger := scanned.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 nonzero
  refine ⟨⟨current.1,current.2.2.2.1,?_,?_,?_,?_,?_,current.2.2.2.2.2.1,
    current.2.2.2.2.2.2,stack,ledger.1⟩,ledger.2⟩
  · exact small
  · exact facts.2.2.2.1
  · change (if s.seen > 0 then 0 else depth) ≤ l.next
    split <;> omega
  · exact facts.2.2.2.2.2.2.2.1
  · intro nv member
    apply current.2.2.2.2.1 nv
    rcases List.mem_append.mp member with member | member
    · exact List.mem_append_left _ member
    · simp only [List.mem_singleton] at member
      subst nv
      simp

theorem recovered_eq (l : Line) (s : LexState) (depth : Nat) :
    recovered l s depth = { refusalState s depth with base := l.next } := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
