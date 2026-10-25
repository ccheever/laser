import Validator.Showcase.LexerLeaf.Simple.TrimmedParts

/-!+[inferred] Rebuild the small loop environment after discarding dead temporaries.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — local footprints and live loop state.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic

def TrimmedFrame (a : EntryInput) (begin finish : Nat) (c : Config) (cursor : Nat) : Prop :=
  Source a c ∧ c.frame.bindings.map (·.decl) = LaserFragment.fn_950.locals ∧
    CellDistinct c.frame ∧ Inputs c (trimmedEnv begin finish cursor)

theorem inputs_cons (hread : c.frame.read c.state n = .ok v) (h : Inputs c env) :
    Inputs c ((n,v)::env) := by
  intro pair hp
  rcases List.mem_cons.mp hp with rfl | hp
  · exact hread
  · exact h pair hp

theorem trimmed_input_begin (h : Inputs c (trimmedEnv begin finish cursor)) :
    c.frame.read c.state "begin@4967" = .ok (u64 begin) := h ("begin@4967",u64 begin) (by simp [trimmedEnv])

theorem trimmed_input_finish (h : Inputs c (trimmedEnv begin finish cursor)) :
    c.frame.read c.state "finish@4980" = .ok (u64 finish) := h ("finish@4980",u64 finish) (by simp [trimmedEnv])

theorem trimmed_input_cursor (h : Inputs c (trimmedEnv begin finish cursor)) :
    c.frame.read c.state "end@5014" = .ok (u64 cursor) := h ("end@5014",u64 cursor) (by simp [trimmedEnv])

theorem trimmed_inputs_of_read (h : Inputs c (trimmedEnv begin finish cursor))
    (frame : t.frame = c.frame)
    (effect : ReadEffect ["begin@4967","finish@4980"] c.frame c.state t.state)
    (hread : t.frame.read t.state "end@5014" = .ok (u64 next)) :
    Inputs t (trimmedEnv begin finish next) := by
  intro pair hp
  simp only [trimmedEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl | rfl
  · change t.frame.read t.state "begin@4967" = .ok (u64 begin)
    rw [frame]
    have he : c.frame.read t.state "begin@4967" = c.frame.read c.state "begin@4967" :=
      effect.1.2.2.2.2.2 _ (by simp)
    exact he.trans (trimmed_input_begin h)
  · change t.frame.read t.state "finish@4980" = .ok (u64 finish)
    rw [frame]
    have he : c.frame.read t.state "finish@4980" = c.frame.read c.state "finish@4980" :=
      effect.1.2.2.2.2.2 _ (by simp)
    exact he.trans (trimmed_input_finish h)
  · exact hread

theorem trimmed_frame_of_read (h : TrimmedFrame a begin finish c cursor)
    (frame : t.frame = c.frame)
    (effect : ReadEffect ["begin@4967","finish@4980"] c.frame c.state t.state)
    (hread : t.frame.read t.state "end@5014" = .ok (u64 next)) :
    TrimmedFrame a begin finish t next := by
  exact ⟨source_of_read h.1 frame effect,by simpa only [frame] using h.2.1,
    by simpa only [frame] using h.2.2.1,trimmed_inputs_of_read h.2.2.2 frame effect hread⟩

end Validator.Showcase.FragmentV1.Lexer.Simple
