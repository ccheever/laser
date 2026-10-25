import Validator.Showcase.LexerCore.RootEof.Resources
import Validator.Showcase.LexerCore.Rules.LocalRestrict

/-!
[inferred] The EOF loop spends the outstanding dedent and EOF credits while
leaving the live stack count unchanged, as the frozen code does.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — outstanding structural-token credit.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

structure Ready (a : EntryInput) (c : Config) (s : LexState)
    (count consumed available : Nat) : Prop where
  current : Current a c s count
  stack : IndentStack a c a.scratch count consumed
  consumedRead : Inputs c [("consumed@5293",u64 consumed)]
  credit : Credit a s.ntok available

def keep : List Name := LexState.names "s@5117" ++
  ["count@5214","n@4773","tok_cap@4807","consumed@5293"]

def inputs (a : EntryInput) (s : LexState) (count consumed : Nat) : Symbolic.Env :=
  s.values "s@5117" ++ [("count@5214",u64 count),("n@4773",u64 a.n),
    ("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 consumed)]

variable {a : EntryInput} {c t : Config} {s next : LexState}
  {count consumed available nextAvailable : Nat} {readonly : List Name}

theorem Ready.reads (h : Ready a c s count consumed available) : Inputs c (inputs a s count consumed) :=
  by simpa [inputs,List.append_assoc] using h.current.2.2.2.2.1.join h.consumedRead

theorem Ready.live (h : Ready a c s count consumed available) : LiveFrame LaserFragment.fn_935 c := h.current.2.1

theorem Ready.bounded (h : Ready a c s count consumed available) : s.Bounded a := h.current.2.2.2.1

theorem Ready.todo (h : Ready a c s count consumed available) (todo : List Task) :
    Ready a { c with todo := todo } s count consumed available := by
  rcases h with ⟨⟨buffers,live,callers,bounded,reads,tokens,refs⟩,stack,consumedRead,credit⟩
  exact ⟨⟨buffers,Split.live_todo live todo,callers,bounded,reads,tokens,refs⟩,stack,consumedRead,credit⟩

theorem Ready.local (h : Ready a c s count consumed available)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : LocalEffect c.frame readonly c.state t.state)
    (ntok : next.ntok = s.ntok) (nref : next.nref = s.nref)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable)
    (reads : Inputs t (inputs a next count consumed)) : Ready a t next count consumed nextAvailable := by
  have buffers : RootBuffers a t :=
    ⟨context_of_same_bytes h.current.1.1 frame effect.2.1 effect.2.2.1,frame ▸ h.current.1.2⟩
  have levelsEq : levelIndent t a.scratch = levelIndent c a.scratch := by
    funext i; simp only [levelIndent,effect.2.1]
  have splitReads : Inputs t ((next.values "s@5117" ++
      [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) ++
      [("consumed@5293",u64 consumed)]) := by simpa [inputs,List.append_assoc] using reads
  have stateInputs := splitReads.append
  refine ⟨⟨buffers,h.live.local frame callers effect,callers.trans h.current.2.2.1,bounded,
    stateInputs.1,?_,?_⟩,?_,stateInputs.2,credit⟩
  · rw [ntok]
    exact tokenPrefix_of_same_bytes h.current.2.2.2.2.2.1 effect.2.1 effect.2.2.1
  · rw [nref]
    simpa only [RefusalPrefix,Initialized,effect.2.1,effect.2.2.1] using h.current.2.2.2.2.2.2
  · simpa only [IndentStack,LevelPrefix,Initialized,levelsEq,effect.2.2.1] using h.stack

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
