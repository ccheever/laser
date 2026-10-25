import Validator.Showcase.LexerCore.Rules.Pure
import Validator.Showcase.LexerCore.Contracts

/-!
[inferred] Bridges between the caller contracts and generic scalar execution.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — abstract cells and exact parameter reads.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules

 theorem agrees_of_inputs (h : Inputs c env) : Symbolic.Agrees c.frame c.state env := by
  intro n v hv
  unfold Symbolic.read at hv
  cases he : env.find? (·.1 == n) with
  | none => simp [he, Option.toExcept] at hv
  | some pair =>
    have hm := List.mem_of_find?_eq_some he
    have hn : (pair.1 == n) = true := @List.find?_some (Name × Value)
      (fun pair => pair.1 == n) pair env he
    have hn : pair.1 = n := of_decide_eq_true hn
    have hv' : pair.2 = v := by simpa [he, Option.toExcept] using hv
    simpa only [hn, hv'] using h pair hm

 theorem inputs_of_agrees (agree : Symbolic.Agrees c.frame c.state env)
    (lookups : ∀ nv ∈ xs, Symbolic.read env nv.1 = .ok nv.2) : Inputs c xs := by
  intro nv hn
  exact agree nv.1 nv.2 (lookups nv hn)

 theorem Inputs.append (h : Inputs c (xs ++ ys)) : Inputs c xs ∧ Inputs c ys := by
  constructor
  · intro nv hn; exact h nv (List.mem_append_left _ hn)
  · intro nv hn; exact h nv (List.mem_append_right _ hn)

 theorem Inputs.join (h : Inputs c xs) (k : Inputs c ys) : Inputs c (xs ++ ys) := by
  intro nv hn
  rcases List.mem_append.mp hn with h' | k'
  · exact h nv h'
  · exact k nv k'

 theorem Inputs.congr (h : Inputs c xs) (frame : t.frame = c.frame)
    (reads : ∀ n v, (n,v) ∈ xs → t.frame.read t.state n = c.frame.read c.state n) :
    Inputs t xs := by
  intro nv hn
  rw [reads nv.1 nv.2 hn]
  exact h nv hn

 theorem context_of_same_bytes (h : Context a c) (frame : t.frame = c.frame)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    Context a t := by
  simpa only [Context, frame, mem, init] using h

 theorem source_of_same_bytes (h : Source a c) (frame : t.frame = c.frame)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    Source a t := by
  exact ⟨context_of_same_bytes h.1 frame mem init, by simpa only [frame] using h.2⟩

 theorem tokens_of_same_bytes (h : Tokens a c) (frame : t.frame = c.frame)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    Tokens a t := by
  exact ⟨context_of_same_bytes h.1 frame mem init, by simpa only [frame] using h.2⟩

 theorem pool_of_same_bytes (h : Pool a c) (frame : t.frame = c.frame)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    Pool a t := by
  refine ⟨context_of_same_bytes h.1 frame mem init, ?_⟩
  simpa only [frame] using h.2

 theorem tokenPrefix_of_same_bytes (h : TokenPrefix a c count)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    TokenPrefix a t count := by
  simpa only [TokenPrefix, Initialized, mem, init] using h

variable {a : EntryInput} {c t : Config} {s : LexState} {start finish available : Nat}

 theorem scanReady_of_local (ready : ScanReady a c s start finish available)
    (frame : t.frame = c.frame) (effect : LocalEffect c.frame readonly c.state t.state) :
    ScanReady a t s start finish available := by
  rcases ready with ⟨src, tok, pool, bounded, nref, base, ordered, finishBound,
    depth, line, seen, first, second, nonspace, noncomment, tokPrefix, credit, room⟩
  exact ⟨source_of_same_bytes src frame effect.2.1 effect.2.2.1,
    tokens_of_same_bytes tok frame effect.2.1 effect.2.2.1,
    pool_of_same_bytes pool frame effect.2.1 effect.2.2.1,
    bounded, nref, base, ordered, finishBound, depth, line, seen, first, second,
    by simpa only [effect.2.1] using nonspace,
    by simpa only [effect.2.1] using noncomment,
    tokenPrefix_of_same_bytes tokPrefix effect.2.1 effect.2.2.1, credit, room⟩

end Validator.Showcase.FragmentV1.Lexer
