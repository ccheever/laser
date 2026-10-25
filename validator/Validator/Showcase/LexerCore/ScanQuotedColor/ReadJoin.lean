import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteArm
import Validator.Showcase.LexerCore.ScanQuotedColor.Ready

/-!
[inferred] Read-only route execution retains all recovery and candidate resources.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — join a completed quoted/color token at the frozen commit boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
variable {start : Nat}

theorem inputs_of_read (input : Inputs c xs) (frame : t.frame = c.frame)
    (effect : ReadEffect readonly c.frame c.state t.state)
    (kept : ∀ nv ∈ xs, nv.1 ∈ readonly) : Inputs t xs := by
  apply input.congr frame
  intro name value member
  have same := effect.1.2.2.2.2.2 name (kept (name,value) member)
  change c.frame.read t.state name = c.frame.read c.state name at same
  rw [frame]
  exact same

theorem read_candidate (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (initialBounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (held : Held c byte cursor finish initial.base)
    (live : LiveFrame LaserFragment.fn_934 t) (frame : t.frame = c.frame)
    (effect : ReadEffect quoteKeep c.frame c.state t.state)
    (advance : cursor < next) (bound : next ≤ finish) (kindBound : kind ≤ 41)
    (cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next))
    (kindRead : t.frame.read t.state "kind@1773" = .ok (u32 kind)) :
    Candidate a c t initial current start finish cursor next available kind current.depth := by
  have afterInv := invariant_of_read_cursor inv frame effect (by
    intro name hn; exact List.mem_append_left _ hn) (by omega) bound cursorRead
  have heldAfter : Held t byte cursor finish initial.base := inputs_of_read held frame effect (by
    intro nv hn
    simp only [Held,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> simp [quoteKeep,scanReadonly])
  refine ⟨inv,flags,initialBounds,live,afterInv.1,afterInv.2.1,afterInv.2.2.1,
    afterInv.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1,advance,bound,kindBound,by omega,?_⟩
  intro nv hn
  simp only [List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at hn
  rcases hn with hs | rfl | rfl | rfl | rfl | rfl
  · exact afterInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 nv (List.mem_append_left _ hs)
  · exact cursorRead
  · exact heldAfter ("begin@1610",u64 cursor) (by simp [Held])
  · exact kindRead
  · exact heldAfter ("end@1289",u64 finish) (by simp [Held])
  · exact heldAfter ("bad_col@1360",u32 (cursor-initial.base+1)) (by simp [Held])

#print axioms read_candidate
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
