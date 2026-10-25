import Validator.Showcase.LexerCore.RootSplit.Contracts

/-!
[inferred] Arithmetic at the indentation/scan boundary, separated from memory
and task transport. These credits account for a later restored stack as well
as for the live one; they are conclusions to establish for each indent arm.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — charge structural tokens and recovery against consumed bytes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

 theorem pending_le_one (s : LexState) : pendingNewline s ≤ 1 := by
  unfold pendingNewline
  split <;> omega

 theorem budget_of_paid (a : EntryInput) (s : LexState) (count : Nat)
    (base : s.base ≤ a.n)
    (paid : s.ntok + (count-1) + pendingNewline s ≤ 2*s.base)
    (capacity : 2*a.n+1 ≤ a.tokenCapacity) : RootBudget a s count := by
  refine ⟨base,paid,?_,?_,capacity⟩ <;> omega

 theorem ledger_of_paid (a : EntryInput) (s : LexState) (count : Nat)
    (base : s.base ≤ a.n)
    (paid : s.ntok + (count-1) + pendingNewline s ≤ 2*s.base)
    (reserve : s.nref = 0 → s.ntok + 2*(count-1) + pendingNewline s ≤ 2*s.base+1)
    (capacity : 2*a.n+1 ≤ a.tokenCapacity) : Ledger a s count :=
  ⟨budget_of_paid a s count base paid capacity,reserve⟩

/-- The three balances the indentation branches must establish before scan.
The restored balance is needed only while tokens have not been suppressed. -/
structure Balances (s : LexState) (oldCount count pos : Nat) : Prop where
  live : s.ntok + (count-1) + pendingNewline s ≤ 2*pos
  reserve : s.nref = 0 → s.ntok + 2*(count-1) + pendingNewline s ≤ 2*pos+1
  restored : s.ntok + (oldCount-1) + pendingNewline s ≤ 2*pos+1

 theorem balances_unchanged (a : EntryInput) (s : LexState) (count pos : Nat)
    (ledger : Ledger a s count) (ordered : s.base ≤ pos) :
    Balances s count count pos := by
  rcases ledger with ⟨⟨_,paid,_,_⟩,reserve⟩
  exact ⟨by omega,fun h => by have := reserve h; omega,by omega⟩

 theorem balances_pop (a : EntryInput) (s : LexState) (count popped pos : Nat)
    (ledger : Ledger a s count) (ordered : s.base ≤ pos)
    (kept : popped < count) (flat : s.depth = 0) :
    Balances {s with ntok := s.ntok + (if s.nref = 0 then popped else 0)}
      count (count-popped) pos := by
  rcases ledger with ⟨⟨_,paid,_,_⟩,reserve⟩
  have pending : pendingNewline s = 0 := by simp [pendingNewline,flat]
  by_cases clean : s.nref = 0
  · have hr := reserve clean
    simp only [pending] at paid hr
    constructor
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
    · intro _
      simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
  · constructor
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
    · intro h; exact False.elim (clean h)
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega

/-- Distinct positive old indents force the new indent to exceed the number
of old non-root levels. This pays the push and its extra restoration reserve. -/
 theorem balances_push (a : EntryInput) (s : LexState) (count pos : Nat)
    (ledger : Ledger a s count) (root : 1 ≤ count)
    (leading : count ≤ pos-s.base) (flat : s.depth = 0) :
    Balances {s with ntok := s.ntok + (if s.nref = 0 then 1 else 0)}
      count (count+1) pos := by
  rcases ledger with ⟨⟨_,paid,_,_⟩,reserve⟩
  have pending : pendingNewline s = 0 := by simp [pendingNewline,flat]
  simp only [pending] at paid
  by_cases clean : s.nref = 0
  · have hr := reserve clean
    simp only [pending] at hr
    constructor
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
    · intro _
      simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
  · constructor
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega
    · intro h; exact False.elim (clean h)
    · simp only [clean,↓reduceIte,pendingNewline,flat]
      omega

 theorem scan_credit (a : EntryInput) (s : LexState) (oldCount count pos finish : Nat)
    (balance : Balances s oldCount count pos) (inside : pos ≤ finish)
    (bound : finish ≤ a.n) (capacity : 2*a.n+1 ≤ a.tokenCapacity) :
    Credit a s.ntok (finish-pos) := by
  have := balance.live
  exact ⟨by omega,capacity⟩

/-- Both post-scan continuations follow from the three pre-scan balances.
The scanner can spend at most one committed token per consumed byte. -/
 theorem continuation_ledgers (a : EntryInput) (l : Line) (before after : LexState)
    (oldCount count savedDepth : Nat)
    (balance : Balances before oldCount count l.pos)
    (base : before.base = l.header.s.base)
    (next : l.finish ≤ l.next) (bound : l.next ≤ a.n)
    (nonblank : l.pos < l.finish)
    (nref : after.nref = before.nref) (afterBase : after.base = before.base)
    (tokens : after.ntok = before.ntok + (if before.nref = 0 then after.seen else 0))
    (seen : after.seen ≤ l.finish-l.pos)
    (noSeen : after.seen = 0 → after.depth = savedDepth)
    (depth : before.depth = savedDepth)
    (capacity : 2*a.n+1 ≤ a.tokenCapacity) :
    Ledger a (succeeded l after) count ∧
    Ledger a (recovered l after savedDepth) oldCount ∧
    Credit a after.ntok (if after.nref = 0 ∧ after.depth = 0 then 1 else 0) := by
  have hp := pending_le_one after
  have hb := pending_le_one before
  have live := balance.live
  have restored := balance.restored
  have newline : (if after.nref = 0 ∧ after.depth = 0 then 1 else 0) +
      pendingNewline after ≤ 1 := by
    unfold pendingNewline
    split <;> split <;> omega
  have recoverPending : pendingNewline (recovered l after savedDepth) ≤ pendingNewline before := by
    by_cases hz : after.seen = 0
    · simp [recovered,hz,depth,pendingNewline]
    · have hs : 0 < after.seen := by omega
      simp [recovered,hs,pendingNewline]
  have recoveryNref : (recovered l after savedDepth).nref ≠ 0 := by
    simp [recovered]
  constructor
  · apply ledger_of_paid a (succeeded l after) count
    · exact bound
    · simp only [succeeded]
      by_cases clean : before.nref = 0
      · simp only [clean,↓reduceIte] at tokens
        by_cases flat : after.depth = 0
        · simp only [nref,clean,flat,↓reduceIte,and_self,pendingNewline]
          omega
        · simp only [flat,↓reduceIte,and_false,pendingNewline]
          omega
      · simp only [clean,↓reduceIte] at tokens
        have dirty : after.nref ≠ 0 := by omega
        simp only [dirty,↓reduceIte,false_and,pendingNewline]
        unfold pendingNewline at live
        split at live <;> split <;> omega
    · intro clean
      have hclean : before.nref = 0 := by exact nref ▸ clean
      have reserve := balance.reserve hclean
      simp only [hclean,↓reduceIte] at tokens
      simp only [succeeded]
      by_cases flat : after.depth = 0
      · simp [flat,nref,hclean,pendingNewline]
        omega
      · simp [flat,pendingNewline]
        omega
    · exact capacity
  · constructor
    · apply ledger_of_paid a (recovered l after savedDepth) oldCount
      · exact bound
      · simp only [recovered] at recoverPending ⊢
        by_cases clean : before.nref = 0
        · simp only [clean,↓reduceIte] at tokens
          omega
        · simp only [clean,↓reduceIte] at tokens
          omega
      · intro h; exact False.elim (recoveryNref h)
      · exact capacity
    · refine ⟨?_,capacity⟩
      by_cases clean : before.nref = 0
      · simp only [clean,↓reduceIte] at tokens
        omega
      · simp only [clean,↓reduceIte] at tokens
        omega

#print axioms balances_pop
#print axioms balances_push
#print axioms continuation_ledgers
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
