import Validator.Showcase.LexerCore.ScanQuotedColor.Syntax
import Validator.Showcase.LexerCore.Rules.LocalRestrict

/-!
[inferred] Unfinished quoted/color tokens may advance i without spending token credit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain recovery state at early returns.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
variable {start : Nat}

theorem read_restrict (h : ReadEffect large f s t) (subset : ∀ name ∈ small, name ∈ large) :
    ReadEffect small f s t := ⟨h.1.restrict subset,h.2⟩

theorem invariant_of_read_cursor
    (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (effect : ReadEffect readonly c.frame c.state t.state)
    (kept : ∀ name ∈ scanReadonly, name ∈ readonly)
    (progress : cursor ≤ next) (bound : next ≤ finish)
    (cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next)) :
    ScanInvariant a t initial current start finish next available := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,⟨badCol,bad,badLower,badUpper⟩,tokPrefix,credit,room,tail⟩
  have reads (name : Name) (member : name ∈ scanReadonly) :
      t.frame.read t.state name = c.frame.read c.state name := by
    rw [frame]
    exact effect.1.2.2.2.2.2 name (kept name member)
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 next)]) := by
    intro nv hn
    simp only [List.mem_append,List.mem_singleton] at hn
    rcases hn with hn | rfl
    · rw [reads nv.1 (by
        simp only [LexState.values,List.mem_cons,List.mem_nil_iff,or_false] at hn
        rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [scanReadonly])]
      exact inputs nv (List.mem_append_left _ hn)
    · exact cursorRead
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    rw [reads "bad_col@1360" (by simp [scanReadonly])]
    exact bad ("bad_col@1360",u32 badCol) (by simp)
  refine ⟨source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    tokens_of_same_bytes tokens frame effect.1.2.1 effect.1.2.2.1,
    pool_of_same_bytes pool frame effect.1.2.1 effect.1.2.2.1,bounded,by omega,bound,finishBound,
    nref,line,base,by omega,by omega,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix effect.1.2.1 effect.1.2.2.1,credit,by omega,?_⟩
  exact template_tail_of_credit a _ _ _ credit (by omega) src.1.1.2.2.1

#print axioms invariant_of_read_cursor
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
