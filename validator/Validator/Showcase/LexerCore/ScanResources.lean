import Validator.Showcase.LexerCore.Contracts

/-!
[inferred] Proof-side resources at the scan-line boundary. These lemmas do not
assume a successful execution and do not change any helper obligation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — remaining-byte credit pays emission and template scratch.
-/
namespace Validator.Showcase.FragmentV1.Lexer

/-- The same remaining-byte charge covers emitted tokens and suppressed tokens.
A completed token consumes at least one byte; whitespace consumes no slot. -/
theorem scan_remaining_credit (a : EntryInput) (committed available used consumed : Nat)
    (credit : Credit a committed available) (spent : used ≤ consumed)
    (within : consumed ≤ available) :
    Credit a (committed+used) (available-used) ∧
      available-consumed ≤ available-used ∧ used ≤ available := by
  rcases credit with ⟨bound, room⟩
  refine ⟨⟨by omega, room⟩, by omega, by omega⟩

/-- Cursor progress, rather than the lexical kind, bounds the new count. -/
theorem scan_token_accounting (initialRef seen cursor start finish available : Nat)
    (progress : seen ≤ cursor-start) (ordered : start ≤ cursor)
    (atEnd : cursor ≤ finish) (room : finish-start ≤ available) :
    let used := if initialRef = 0 then seen else 0
    used ≤ cursor-start ∧ used ≤ available ∧
      finish-cursor ≤ available-used := by
  dsimp
  split <;> omega

/-- Opening one bracket per completed token cannot overflow the source bound. -/
theorem scan_depth_bound (a : EntryInput) (initialDepth start cursor finish depth : Nat)
    (initial : initialDepth ≤ start) (ordered : start ≤ cursor)
    (cursorBound : cursor ≤ finish) (finishBound : finish ≤ a.n)
    (charge : depth ≤ initialDepth+(cursor-start)) : depth ≤ a.n := by
  omega

/-- A failed token may advance the cursor, but its diagnostic column is always
computed from that token's beginning, which remains inside the admitted line. -/
theorem scan_column_bound (a : EntryInput) (base start cursor finish : Nat)
    (baseBound : base ≤ start) (ordered : start ≤ cursor)
    (cursorBound : cursor < finish) (finishBound : finish ≤ a.n)
    (maxInput : a.n ≤ 16777214) :
    1 ≤ cursor-base+1 ∧ cursor-base+1 ≤ finish-base+1 ∧
      cursor-base+1 < 2^32 ∧
      (cursor-base+1)+(finish-cursor) ≤ a.n+1 := by
  omega

/-- Token and template writes fit one common footprint, including after
refusal suppression. The scratch tail starts at the current committed count. -/
theorem scan_tail_subrange (a : EntryInput) (initialCount start cursor finish count : Nat)
    (ordered : start ≤ cursor) (cursorBound : cursor ≤ finish)
    (charge : count-initialCount ≤ cursor-start) (monotone : initialCount ≤ count) :
    ∀ addr, TokenRange a count (finish-cursor) addr →
      TokenRange a initialCount (finish-start) addr := by
  intro addr h
  unfold TokenRange ByteRange at *
  omega

/-- One emitted record is inside the same footprint when its token advances. -/
theorem scan_emit_subrange (a : EntryInput) (initialCount start cursor finish count : Nat)
    (ordered : start ≤ cursor) (cursorBound : cursor < finish)
    (charge : count-initialCount ≤ cursor-start) (monotone : initialCount ≤ count) :
    ∀ addr, TokenRange a count 1 addr →
      TokenRange a initialCount (finish-start) addr := by
  intro addr h
  unfold TokenRange ByteRange at *
  omega

/-- Instantiate the invariant after the two real cursor-initialization writes.
The execution proof supplies their resulting reads; all other resources come
from the call-site precondition. -/
theorem scan_invariant_initial (a : EntryInput) (c : Config) (s : LexState)
    (start finish available : Nat) (ready : ScanReady a c s start finish available)
    (reads : Inputs c (s.values "s@1319" ++ [("i@1393", u64 start)]))
    (bad : Inputs c [("bad_col@1360", u32 1)]) :
    ScanInvariant a c s s start finish start available := by
  rcases ready with ⟨source, tokens, pool, bounded, nref, base, ordered, finishBound,
    depth, line, seen, first, second, nonspace, noncomment, tokPrefix, credit, room⟩
  have capacity := source.1.1.2.2.1
  refine ⟨source, tokens, pool, bounded, Nat.le_refl _, by omega, finishBound,
    rfl, rfl, rfl, ?_, ?_, ?_, reads, ?_, tokPrefix, ?_, ?_, ?_⟩
  · omega
  · omega
  · simp [seen]
  · exact ⟨1, bad, by omega, by omega⟩
  · simpa using credit
  · simpa using room
  · exact template_tail_of_credit a s.ntok available (finish-start) credit room capacity

variable {a : EntryInput} {c : Config} {initial current : LexState}
  {start finish cursor available : Nat}

/-- Recover the single charge needed at every helper call from the invariant. -/
theorem ScanInvariant.call_resources
    (h : ScanInvariant a c initial current start finish cursor available) :
    current.ntok ≤ a.tokenCapacity ∧
      Credit a current.ntok (available-(current.ntok-initial.ntok)) ∧
      TemplateTail a current.ntok current.ntok (finish-cursor) ∧
      (cursor < finish → 1 ≤ available-(current.ntok-initial.ntok)) := by
  rcases h with ⟨source, tokens, pool, bounded, ordered, cursorBound, finishBound,
    nref, line, base, seen, depth, ntok, reads, bad, tokPrefix, credit, room, tail⟩
  exact ⟨bounded.1, credit, tail, by omega⟩

#print axioms scan_remaining_credit
#print axioms scan_token_accounting
#print axioms scan_depth_bound
#print axioms scan_column_bound
#print axioms scan_tail_subrange
#print axioms scan_emit_subrange
#print axioms scan_invariant_initial
#print axioms ScanInvariant.call_resources
end Validator.Showcase.FragmentV1.Lexer
