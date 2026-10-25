import Validator.Showcase.LexerCore.RootIndentScan.Ledger

/-!
[inferred] Indentation refusals skip scan but still owe the exact recovery
ledger. This predicate introduction uses proved balances, with no run premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — continuation credits for skipped scan calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

 theorem skipped_scan_ready (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (count savedDepth code badCol : Nat) (facts : LineFacts a c l)
    (current : Current a c s count)
    (nref : s.nref = l.header.s.nref) (line : s.line = l.header.s.line+1)
    (base : s.base = l.header.s.base) (depth : s.depth = savedDepth)
    (stack : IndentStack a c a.scratch count l.pos)
    (saved : SavedSnapshot a c l.header.count savedDepth s.base)
    (balance : Balances s l.header.count count l.pos)
    (seen : s.seen = 0) (first : s.first = 0) (second : s.second = 0)
    (codeLo : 1 ≤ code) (codeHi : code ≤ 7)
    (colLo : 1 ≤ badCol) (colHi : badCol ≤ l.finish-s.base+1)
    (inputs : Inputs c [("refusal@6753",u32 code),("bad_col@6782",u32 badCol)])
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ScannedReady a c l s count savedDepth code badCol := by
  have keep := facts
  rcases facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,nonspace,noncomment,lineInputs⟩
  have ledgers := continuation_ledgers a l s s l.header.count count savedDepth balance base
    finishNext nextBound posFinish rfl rfl (by simp [seen]) (by omega)
    (by intro _; exact depth) depth current.1.1.1.2.1
  refine ⟨keep,current,nref,line,base,stack,saved,saved.2.1,codeHi,colLo,colHi,
    by omega,by omega,?_,?_,?_,?_,inputs,todo⟩
  · intro _; exact ⟨depth,first,second⟩
  · intro zero; omega
  · intro _; exact ledgers.2.1
  · simp only [show code ≠ 0 from by omega,false_and,↓reduceIte]
    exact ⟨by have paid := balance.live; have bound := nextBound; omega,current.1.1.1.2.1⟩

#print axioms skipped_scan_ready
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
