import Validator.Showcase.LexerCore.Contracts

/-!
[inferred] (orchestrator) Exactly two phase-1 proof deferrals, assigned to D.
All contract definitions are complete. Neither theorem claims proved totality
until its phase-2 proof replaces the explicitly permitted `sorry`.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose exact frozen calls and checked exits.
-/
namespace Validator.Showcase.FragmentV1.Lexer

/-- Plan: strengthen the outer loop with ScanInvariant and rank finish-cursor.
Prepare actual callee frames and use Hoare.call_summary_rule at each frozen site.
The decimal loops establish NumberSlice before :110; ident/vendor/punct give
strict progress; string/color branches discharge their guards locally. The
remaining-byte credit gives both emit's free slot and template_end's disjoint
tail, including after refusal suppression. Prove bounds and initialized prefixes
on every return, and all independent annotation checks on continue/break edges.
The returned state supplies ScanReturned before the real return transition. -/
theorem scan_line_summary (a : EntryInput) (helpers : HelperSummaries a) :
    scan_line_contract a := by
  sorry

/-- Plan: establish RootInvariant from RootEntry, initializing only Level[0].
Induct on n-base; the physical-line and trimming loops give base ≤ pos < end ≤ n
on the nonblank path. Spend RootBudget credits for synthetic newline, indentation
push/pop, scan_line and line-end emission. Charge each new strict indent to its
line's leading bytes; indentation_slots_of_charge gives the next slot, and copy
the initialized prefix into SavedSnapshot. On error restore that charged prefix,
select depth by seen, initialize exactly one refusal, and break at twenty.
On success pay newline/pending-newline debt, advance base strictly, and preserve
the two-credit invariant. EOF pays all dedent debts and its one reserved slot.
Execute the root's actual return, prove observeChecked succeeds (also n=0), and
combine every access/footprint with Hoare.run_prefix and Hoare.loop_rule. -/
theorem lex_spans_summary (a : EntryInput) (helpers : HelperSummaries a) :
    lex_spans_contract a := by
  have scan := scan_line_summary a helpers
  sorry

#print axioms scan_line_summary
#print axioms lex_spans_summary
end Validator.Showcase.FragmentV1.Lexer
