import Validator.Showcase.LexerCore.RootStructural.Syntax
import Validator.Showcase.LexerCore.Proofs

/-! [inferred] Success accounting closes the next root header after the actual writes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict outer progress and budget preservation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

/-- Every success continuation is an ordinary, strictly advanced header.
The conditional ledger was established by the indentation/scan stage. -/
theorem progressed_of_success (a : EntryInput) (c t : Config) (l : Line)
    (s : LexState) (count savedDepth badCol : Nat)
    (ready : ScannedReady a c l s count savedDepth 0 badCol)
    (current : Current a t (succeeded l s) count)
    (stack : IndentStack a t a.scratch count l.next)
    (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (todo : t.todo = headTasks (some [a.n-l.header.s.base])) :
    Progressed a l.header.s.base t := by
  rcases ready with ⟨facts,_,nref,line,base,_,_,savedBound,_,_,_,_,depth,_,success,_,_,_,_⟩
  rcases facts with ⟨header,inside,posLower,posUpper,finishNext,nextBound,advanced,_,_,_⟩
  have old := header.1
  have oldLine : l.header.s.line ≤ l.header.s.base := old.2.2.2.1
  have oldRef : l.header.s.nref < 20 := old.2.2.1
  have oldRefLine : l.header.s.nref ≤ l.header.s.line := old.2.2.2.2.2.1
  have ledger := (success rfl).2
  rcases current with ⟨buffers,live,callers,bounded,inputs,tokPrefix,refs⟩
  let h : Head := ⟨t,succeeded l s,count,some [a.n-l.header.s.base]⟩
  refine Or.inr ⟨h,?_,rfl,advanced⟩
  refine ⟨?_,ledger.2,live,callers,?_,todo,Or.inr ⟨a.n-l.header.s.base,rfl,?_⟩⟩
  · refine ⟨buffers,bounded,?_,?_,?_,?_,?_,tokPrefix,refs,stack,ledger.1⟩
    · change s.nref < 20; omega
    · change s.line ≤ l.next; omega
    · change s.depth ≤ l.next; omega
    · change s.nref ≤ s.line; omega
    · exact inputs.append.1.join (by
        intro nv hn
        have eq : nv = ("count@5214",u64 count) := List.mem_singleton.mp hn
        subst nv
        exact inputs _ (by simp))
  · intro nv hn
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl | rfl
    · exact inputs _ (by simp)
    · exact inputs _ (by simp)
    · exact consumed _ (by simp)
  · change a.n-l.next < a.n-l.header.s.base
    omega

#print axioms progressed_of_success
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
